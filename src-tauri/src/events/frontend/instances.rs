use super::Error;

use crate::events::outbound::keypad::cancel_key_logic;
use crate::key_logic;

use crate::shared::{Action, ActionContext, ActionInstance, ActionState, Context, config_dir};
use crate::store::profiles::{LocksMut, acquire_locks, acquire_locks_mut, get_instance_mut, get_slot, get_slot_mut, save_profile_now};

use tauri::{AppHandle, Emitter, Manager, command};
use tokio::fs::remove_dir_all;

#[command]
pub async fn create_instance(app: AppHandle, mut action: Action, context: Context, parent_context: Option<ActionContext>) -> Result<Option<ActionInstance>, Error> {
	if !action.controllers.contains(&context.controller) {
		return Ok(None);
	}

	if action.uuid == key_logic::UUID && (context.controller != "Keypad" || action.plugin != "opendeck") {
		return Ok(None);
	}

	if context.controller == "Encoder" {
		let _ = crate::shared::initialise_encoder_layout(&mut action, None);
	}

	let mut locks = acquire_locks_mut().await;
	let slot = get_slot_mut(&context, &mut locks).await?;

	if let Some(root) = slot {
		let Some(parent_context) = parent_context else { return Ok(None) };
		let Some(index) = root.walk().map(|item| item.context.index).max().and_then(|max| max.checked_add(1)) else {
			return Ok(None);
		};
		let Some(parent) = root.find_mut(&parent_context) else { return Ok(None) };
		if !parent.accepts_child(&action) {
			return Ok(None);
		}
		if parent.action.uuid == key_logic::UUID {
			let mut settings: key_logic::Settings = serde_json::from_value(parent.settings.clone())?;
			if !settings.add(index) {
				return Ok(None);
			}
			cancel_key_logic(parent).await;
			parent.settings = serde_json::to_value(settings)?;
		}
		let children = parent.children.as_mut().unwrap();

		let instance = ActionInstance {
			action: action.clone(),
			context: ActionContext::from_context(context.clone(), index),
			states: action.states.clone(),
			current_state: 0,
			settings: serde_json::Value::Object(serde_json::Map::new()),
			children: (action.uuid == "opendeck.multiaction").then(Vec::new),
		};
		children.push(instance.clone());

		if parent.action.uuid == "opendeck.toggleaction" && parent.states.len() < children.len() {
			parent.states.push(crate::shared::ActionState {
				image: "opendeck/toggle-action.png".to_owned(),
				..Default::default()
			});
			let _ = update_state(&app, parent.context.clone(), &mut locks).await;
		}

		save_profile_now(&context.device, &mut locks).await?;
		drop(locks);
		let _ = crate::events::outbound::will_appear::will_appear(&instance).await;

		let locks = acquire_locks().await;
		let slot = get_slot(&context, &locks).await?.clone();
		Ok(slot)
	} else if parent_context.is_some() {
		Ok(None)
	} else {
		let instance = ActionInstance {
			action: action.clone(),
			context: ActionContext::from_context(context.clone(), 0),
			states: action.states.clone(),
			current_state: 0,
			settings: if action.uuid == key_logic::UUID {
				serde_json::to_value(key_logic::Settings::default())?
			} else {
				serde_json::json!({})
			},
			children: if matches!(action.uuid.as_str(), "opendeck.multiaction" | "opendeck.toggleaction" | key_logic::UUID) {
				Some(vec![])
			} else {
				None
			},
		};

		*slot = Some(instance.clone());
		let slot = slot.clone();

		save_profile_now(&context.device, &mut locks).await?;
		let _ = crate::events::outbound::will_appear::will_appear(&instance).await;

		Ok(slot)
	}
}

fn instance_images_dir(context: &ActionContext) -> std::path::PathBuf {
	config_dir()
		.join("images")
		.join(&context.device)
		.join(&context.profile)
		.join(format!("{}.{}.{}", context.controller, context.position, context.index))
}

fn relocate_child(instance: &mut ActionInstance, destination: &Context) {
	instance.context = ActionContext::from_context(destination.clone(), instance.context.index);
	for (state, original) in instance.states.iter_mut().zip(&instance.action.states) {
		state.image = if original.image.is_empty() { instance.action.icon.clone() } else { original.image.clone() };
	}
}

async fn discard(instance: &ActionInstance) {
	for item in instance.walk() {
		let _ = crate::events::outbound::will_appear::will_disappear(item, item.context.index == 0).await;
		let _ = remove_dir_all(instance_images_dir(&item.context)).await;
	}
}

#[command]
pub async fn move_instance(source: Context, destination: Context, retain: bool) -> Result<Option<ActionInstance>, Error> {
	if source.controller != destination.controller {
		return Ok(None);
	}

	{
		let locks = crate::store::profiles::acquire_locks().await;
		let dst = crate::store::profiles::get_slot(&destination, &locks).await?;
		if dst.is_some() {
			return Ok(None);
		}
	}

	let mut locks = acquire_locks_mut().await;
	let src = get_slot_mut(&source, &mut locks).await?;

	let Some(mut new) = src.clone() else {
		return Ok(None);
	};
	new.context = ActionContext::from_context(destination.clone(), 0);
	for child in new.children.iter_mut().flatten() {
		for instance in child.children.iter_mut().flatten() {
			relocate_child(instance, &destination);
		}
		relocate_child(child, &destination);
	}

	let old_dir = instance_images_dir(&src.as_ref().unwrap().context);
	let new_dir = instance_images_dir(&new.context);
	let _ = tokio::fs::create_dir_all(&new_dir).await;
	if let Ok(files) = old_dir.read_dir() {
		for file in files.flatten() {
			let _ = tokio::fs::copy(file.path(), new_dir.join(file.file_name())).await;
		}
	}
	for state in new.states.iter_mut() {
		let path = std::path::Path::new(&state.image);
		if path.starts_with(&old_dir) {
			state.image = new_dir.join(path.strip_prefix(&old_dir).unwrap()).to_string_lossy().into_owned();
		}

		if let Some(image_override) = state.image_override.as_mut() {
			let override_path = std::path::Path::new(image_override);
			if override_path.starts_with(&old_dir) {
				*image_override = new_dir.join(override_path.strip_prefix(&old_dir).unwrap()).to_string_lossy().into_owned();
			}
		}
	}

	let dst = get_slot_mut(&destination, &mut locks).await?;
	*dst = Some(new.clone());

	if !retain {
		let src = get_slot_mut(&source, &mut locks).await?;
		if let Some(old) = src {
			cancel_key_logic(old).await;
			discard(old).await;
		}
		*src = None;
	}

	for item in new.walk() {
		let _ = crate::events::outbound::will_appear::will_appear(item).await;
	}

	save_profile_now(&destination.device, &mut locks).await?;

	Ok(Some(new))
}

#[command]
pub async fn remove_instance(context: ActionContext) -> Result<Option<ActionInstance>, Error> {
	let mut locks = acquire_locks_mut().await;
	let slot = get_slot_mut(&(&context).into(), &mut locks).await?;
	let Some(instance) = slot else {
		return Ok(None);
	};

	cancel_key_logic(instance).await;
	if instance.context == context {
		discard(instance).await;
		*slot = None;
	} else {
		let Some(instance) = instance.parent_of_mut(&context) else { return Ok(None) };
		let children = instance.children.as_mut().unwrap();
		for (index, child) in children.iter().enumerate() {
			if child.context == context {
				discard(child).await;
				children.remove(index);

				if instance.action.uuid == key_logic::UUID
					&& let Some(patterns) = instance.settings["patterns"].as_object_mut()
				{
					patterns.remove(&context.index.to_string());
				}

				if instance.action.uuid == "opendeck.multiaction"
					&& let Some(settings) = instance.settings.as_object_mut()
					&& let Some(delays) = settings.get_mut("delays").and_then(|v| v.as_array_mut())
				{
					if index == 0 {
						if !delays.is_empty() {
							delays.remove(0);
						}
					} else if index - 1 < delays.len() {
						delays.remove(index - 1);
					}
				}

				break;
			}
		}
		if instance.action.uuid == "opendeck.toggleaction" {
			if instance.current_state as usize >= children.len() {
				instance.current_state = if children.is_empty() { 0 } else { children.len() as u16 - 1 };
			}
			if !children.is_empty() {
				instance.states.pop();
				let _ = update_state(crate::APP_HANDLE.get().unwrap(), instance.context.clone(), &mut locks).await;
			}
		}
	}

	save_profile_now(&context.device, &mut locks).await?;

	Ok(get_slot_mut(&(&context).into(), &mut locks).await?.clone())
}

#[derive(Clone, serde::Serialize)]
struct UpdateStateEvent {
	context: ActionContext,
	contents: Option<ActionInstance>,
}

pub async fn update_state(app: &AppHandle, context: ActionContext, locks: &mut LocksMut<'_>) -> Result<(), anyhow::Error> {
	let window = app.get_webview_window("main").unwrap();
	window.emit(
		"update_state",
		UpdateStateEvent {
			contents: get_instance_mut(&context, locks).await?.cloned(),
			context,
		},
	)?;
	Ok(())
}

#[command]
pub async fn set_state(context: ActionContext, index: u16, mut state: ActionState) -> Result<(), Error> {
	let mut locks = acquire_locks_mut().await;
	let info = crate::shared::DEVICES.get(&context.device).ok_or_else(|| Error::new("Device not found".to_owned()))?.value().clone();
	if !crate::store::profiles::get_device_profiles(&context.device)?.contains(&context.profile) {
		return Err(Error::new("Profile no longer exists".to_owned()));
	}
	let reference = get_instance_mut(&context, &mut locks).await?.ok_or_else(|| Error::new("Action no longer exists".to_owned()))?;
	let existing = reference.states.get_mut(index as usize).ok_or_else(|| Error::new("State no longer exists".to_owned()))?;
	// The general image/title editor must not overwrite a newer page destination.
	if reference.action.plugin == "opendeck" && reference.action.uuid == "opendeck.page.jump" && index == 0 {
		state.name = existing.name.clone();
	}
	let old = std::mem::replace(existing, state);
	let clone = reference.clone();
	let store = locks.profile_stores.get_profile_store_mut(&info, &context.profile).await?;
	if let Err(error) = store.save() {
		if let Some(reference) = get_instance_mut(&context, &mut locks).await? {
			reference.states[index as usize] = old;
		}
		return Err(error.into());
	}
	store.value.stale = false;
	crate::events::outbound::states::title_parameters_did_change(&clone, index).await?;
	Ok(())
}

#[command]
pub async fn set_page_destination(app: AppHandle, context: ActionContext, target: String) -> Result<ActionInstance, Error> {
	use crate::store::profile_pages::{page_number, page_token, root_id};
	let mut locks = acquire_locks_mut().await;
	let info = crate::shared::DEVICES.get(&context.device).ok_or_else(|| Error::new("Device not found".to_owned()))?.value().clone();
	let ids = crate::store::profiles::get_device_profiles(&context.device)?;
	if context.index != 0 || context.controller != "Keypad" || !ids.contains(&context.profile) || !ids.contains(&target) || root_id(&target) != root_id(&context.profile) {
		return Err(Error::new("Invalid page destination".to_owned()));
	}
	let instance = get_instance_mut(&context, &mut locks).await?.ok_or_else(|| Error::new("Action no longer exists".to_owned()))?;
	if instance.action.plugin != "opendeck" || instance.action.uuid != "opendeck.page.jump" {
		return Err(Error::new("Not a page jump action".to_owned()));
	}
	let state = instance.states.first_mut().ok_or_else(|| Error::new("Page action has no state".to_owned()))?;
	let old = state.clone();
	// Preserve custom titles. Only update the automatically generated number.
	if state.text == state.name.split('~').next().unwrap_or("") {
		state.text = page_number(&target).to_string();
	}
	state.name = page_token(&target).to_owned();
	let updated = instance.clone();
	let store = locks.profile_stores.get_profile_store_mut(&info, &context.profile).await?;
	if let Err(error) = store.save() {
		if let Some(instance) = get_instance_mut(&context, &mut locks).await? {
			instance.states[0] = old;
		}
		return Err(error.into());
	}
	store.value.stale = false;
	let _ = update_state(&app, context, &mut locks).await;
	Ok(updated)
}

/// Persist one field of the bundled switch-profile action. A device change
/// keeps existing targets where possible, otherwise chooses an available root.
#[command]
pub async fn set_switch_profile_target(app: AppHandle, context: ActionContext, target_device: String, field: String, target: Option<String>) -> Result<ActionInstance, Error> {
	use crate::store::profile_pages::root_id;
	use crate::store::profiles::get_device_profiles;

	let mut locks = acquire_locks_mut().await;
	let info = crate::shared::DEVICES.get(&context.device).ok_or_else(|| Error::new("Device not found".to_owned()))?.value().clone();
	if !get_device_profiles(&context.device)?.contains(&context.profile) || !crate::shared::DEVICES.contains_key(&target_device) {
		return Err(Error::new("Device or profile no longer exists".to_owned()));
	}
	let mut roots = get_device_profiles(&target_device)?;
	roots.retain(|id| root_id(id) == id);
	roots.sort();
	roots.dedup();

	let instance = get_instance_mut(&context, &mut locks).await?.ok_or_else(|| Error::new("Action no longer exists".to_owned()))?;
	if !instance.is_starterpack_switch_profile() {
		return Err(Error::new("Not a Switch Profile action".to_owned()));
	}
	let old = instance.settings.clone();
	let mut settings = old.as_object().cloned().unwrap_or_default();
	let current_device = settings.get("device").and_then(|value| value.as_str()).filter(|id| !id.is_empty()).unwrap_or(&context.device);
	if field == "device" {
		let fallback = roots
			.iter()
			.find(|id| id.as_str() == "Default")
			.or_else(|| roots.first())
			.ok_or_else(|| Error::new("No profiles found".to_owned()))?;
		settings.insert("device".to_owned(), target_device.clone().into());
		for key in ["profile", "anticlockwise", "clockwise"] {
			let previous = settings.get(key).and_then(|value| value.as_str()).unwrap_or("Default");
			if !roots.iter().any(|id| id == previous) {
				settings.insert(key.to_owned(), fallback.clone().into());
			}
		}
	} else {
		if current_device != target_device || !(field == "profile" || (context.controller == "Encoder" && matches!(field.as_str(), "anticlockwise" | "clockwise"))) {
			return Err(Error::new("Invalid or stale profile field".to_owned()));
		}
		let target = target.filter(|id| roots.contains(id)).ok_or_else(|| Error::new("Profile no longer exists".to_owned()))?;
		settings.insert("device".to_owned(), target_device.into());
		settings.insert(field, target.into());
	}
	instance.settings = serde_json::Value::Object(settings);
	let updated = instance.clone();
	let store = locks.profile_stores.get_profile_store_mut(&info, &context.profile).await?;
	if let Err(error) = store.save() {
		if let Some(instance) = get_instance_mut(&context, &mut locks).await? {
			instance.settings = old;
		}
		return Err(error.into());
	}
	store.value.stale = false;
	if let Err(error) = crate::events::outbound::settings::did_receive_settings(&updated, false).await {
		log::warn!("Failed to notify Switch Profile plugin about settings: {error}");
	}
	let _ = update_state(&app, context, &mut locks).await;
	Ok(updated)
}

#[command]
pub async fn set_key_logic(context: ActionContext, change: key_logic::Change) -> Result<serde_json::Value, Error> {
	let mut locks = acquire_locks_mut().await;
	if context.index != 0 || context.controller != "Keypad" || locks.device_stores.get_selected_profile(&context.device)? != context.profile {
		return Err(Error::new("Invalid or inactive key".to_owned()));
	}
	let parent = get_instance_mut(&context, &mut locks).await?.ok_or_else(|| Error::new("Key no longer exists".to_owned()))?;
	if parent.action.plugin != "opendeck" || parent.action.uuid != key_logic::UUID {
		return Err(Error::new("Not a Key Logic action".to_owned()));
	}
	let mut settings: key_logic::Settings = serde_json::from_value(parent.settings.clone())?;
	settings.change(change)?;
	cancel_key_logic(parent).await;
	let updated = serde_json::to_value(settings)?;
	let old = std::mem::replace(&mut parent.settings, updated.clone());
	if let Err(error) = save_profile_now(&context.device, &mut locks).await {
		if let Some(parent) = get_instance_mut(&context, &mut locks).await? {
			parent.settings = old;
		}
		return Err(error.into());
	}
	Ok(updated)
}

#[command]
pub async fn set_child_delay(parent_context: ActionContext, index: usize, delay_ms: u64) -> Result<serde_json::Value, Error> {
	let mut locks = acquire_locks_mut().await;
	let Some(parent) = get_instance_mut(&parent_context, &mut locks).await? else {
		return Ok(serde_json::Value::Null);
	};

	if parent.action.uuid != "opendeck.multiaction" || index >= parent.children.as_ref().map_or(0, |children| children.len().saturating_sub(1)) {
		return Err(Error::new("Invalid Multi Action step".to_owned()));
	}

	let delays = parent.settings.get_mut("delays").and_then(|v| v.as_array_mut());
	if let Some(arr) = delays {
		if arr.len() <= index {
			arr.resize(index + 1, serde_json::json!(100));
		}
		arr[index] = serde_json::json!(delay_ms);
	} else {
		if !parent.settings.is_object() {
			parent.settings = serde_json::Value::Object(serde_json::Map::new());
		}
		let map = parent.settings.as_object_mut().unwrap();
		let mut arr = vec![serde_json::json!(100); index + 1];
		arr[index] = serde_json::json!(delay_ms);
		map.insert("delays".to_string(), serde_json::Value::Array(arr));
	}
	let parent_settings = parent.settings.clone();

	save_profile_now(&parent_context.device, &mut locks).await?;
	Ok(parent_settings)
}

#[command]
pub async fn update_image(context: Context, image: Option<String>) {
	if Some(&context.profile) != crate::store::profiles::DEVICE_STORES.write().await.get_selected_profile(&context.device).ok().as_ref() {
		return;
	}

	if let Err(error) = crate::events::outbound::devices::update_image(context, image).await {
		log::warn!("Failed to update device image: {}", error);
	}
}

#[command]
pub async fn trigger_virtual_press(context: Context) -> Result<(), Error> {
	let event = || crate::events::inbound::PayloadEvent {
		payload: crate::events::inbound::devices::PressPayload {
			device: context.device.clone(),
			position: context.position,
		},
	};
	match context.controller.as_str() {
		"Keypad" => {
			crate::events::inbound::devices::key_down(event()).await?;
			tokio::time::sleep(std::time::Duration::from_millis(100)).await;
			crate::events::inbound::devices::key_up(event()).await?;
		}
		"Encoder" => {
			crate::events::inbound::devices::encoder_down(event()).await?;
			tokio::time::sleep(std::time::Duration::from_millis(100)).await;
			crate::events::inbound::devices::encoder_up(event()).await?;
		}
		_ => {}
	}

	Ok(())
}

#[derive(Clone, serde::Serialize)]
struct KeyMovedEvent {
	context: Context,
	pressed: bool,
}

pub async fn key_moved(app: &AppHandle, context: Context, pressed: bool) -> Result<(), anyhow::Error> {
	let window = app.get_webview_window("main").unwrap();
	window.emit("key_moved", KeyMovedEvent { context, pressed })?;
	Ok(())
}
