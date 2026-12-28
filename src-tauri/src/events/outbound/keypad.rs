use super::{GenericInstancePayload, send_to_plugin};

use crate::events::frontend::instances::{key_moved, update_state};
use crate::key_logic::{self, Dispatch, Input, Sequence};
use crate::shared::{ActionContext, ActionInstance, Context};
use crate::store::profiles::{LocksMut, acquire_locks_mut, get_instance_mut, get_slot_mut, mark_profile_stale};

use std::sync::LazyLock;
use std::time::{Duration, Instant};

use dashmap::DashMap;
use serde::Serialize;

static KEY_DOWN_TARGETS: LazyLock<DashMap<(String, u8), Context>> = LazyLock::new(DashMap::new);

#[derive(Serialize)]
struct KeyEvent {
	event: &'static str,
	action: String,
	context: ActionContext,
	device: String,
	payload: GenericInstancePayload,
}

static SEQUENCES: LazyLock<DashMap<ActionContext, Sequence>> = LazyLock::new(DashMap::new);

impl KeyEvent {
	fn new(instance: &ActionInstance, event: &'static str) -> Self {
		Self {
			event,
			action: instance.action.uuid.clone(),
			context: instance.context.clone(),
			device: instance.context.device.clone(),
			payload: GenericInstancePayload::new(instance),
		}
	}
}

async fn send_key(instance: &ActionInstance, event: &'static str) -> anyhow::Result<()> {
	send_to_plugin(&instance.action.plugin, &KeyEvent::new(instance, event)).await
}

// Snapshot plugin payloads while the device is connected. Both standalone and
// nested Multi Actions release the profile locks before the first delay.
fn multi_action(action: &ActionInstance) -> impl Future<Output = anyhow::Result<()>> + Send + 'static + use<> {
	let steps: Vec<_> = action
		.children
		.iter()
		.flatten()
		.enumerate()
		.map(|(i, child)| {
			let delay = action.settings["delays"][i].as_u64().unwrap_or(100);
			(child.action.plugin.clone(), KeyEvent::new(child, "keyDown"), delay)
		})
		.collect();
	let context = action.context.clone();
	async move {
		for (plugin, mut event, delay) in steps {
			if !crate::shared::DEVICES.contains_key(&context.device) {
				return Ok(());
			}
			send_to_plugin(&plugin, &event).await?;
			tokio::time::sleep(Duration::from_millis(100)).await;
			event.event = "keyUp";
			send_to_plugin(&plugin, &event).await?;
			if delay > 0 {
				tokio::time::sleep(Duration::from_millis(delay)).await;
			}
		}

		let mut locks = acquire_locks_mut().await;
		if !crate::shared::DEVICES.contains_key(&context.device) || locks.device_stores.get_selected_profile(&context.device)? != context.profile {
			return Ok(());
		}
		if let Some(instance) = get_instance_mut(&context, &mut locks).await?
			&& instance.action.uuid == "opendeck.multiaction"
			&& let Some(children) = &mut instance.children
		{
			for child in &mut *children {
				if child.states.len() == 2 && !child.action.disable_automatic_states {
					child.current_state = (child.current_state + 1) % 2;
				}
			}
			for child in children.iter().map(|x| x.context.clone()).collect::<Vec<_>>() {
				let _ = update_state(crate::APP_HANDLE.get().unwrap(), child, &mut locks).await;
			}
			mark_profile_stale(&context.device, &mut locks).await?;
		}
		Ok(())
	}
}

/// Called under the profile locks, before changing a binding or sending willDisappear.
pub async fn cancel_key_logic(parent: &ActionInstance) {
	if let Some((_, Sequence::Held(index))) = SEQUENCES.remove(&parent.context)
		&& let Some(child) = parent.children.iter().flatten().find(|child| child.context.index == index)
		&& child.children.is_none()
		&& let Err(error) = send_key(child, "keyUp").await
	{
		log::warn!("Failed to release Key Logic action: {error}");
	}
}

/// Return the child to refresh if the host changed its automatic state.
async fn dispatch(parent: &mut ActionInstance, event: Dispatch) -> anyhow::Result<Option<ActionContext>> {
	let (index, down, up) = match event {
		Dispatch::Tap(index) => (index, true, true),
		Dispatch::Press(index) => (index, true, false),
		Dispatch::Release(index) => (index, false, true),
	};
	let Some(child) = parent.children.iter_mut().flatten().find(|child| child.context.index == index) else {
		return Ok(None);
	};
	if child.action.uuid == "opendeck.multiaction" {
		if down {
			let run = multi_action(child);
			tokio::spawn(async move {
				if let Err(error) = run.await {
					log::warn!("Failed to run nested Multi Action: {error}");
				}
			});
		}
		return Ok(None);
	}

	if down {
		send_key(child, "keyDown").await?;
	}
	let automatic = up && child.states.len() == 2 && !child.action.disable_automatic_states;
	if automatic {
		child.current_state = (child.current_state + 1) % 2;
	}
	if up {
		send_key(child, "keyUp").await?;
	}
	Ok(automatic.then(|| child.context.clone()))
}

async fn process_input(context: &ActionContext, input: Input, locks: &mut LocksMut<'_>) -> anyhow::Result<Option<Instant>> {
	let Some(parent) = get_instance_mut(context, locks).await? else { return Ok(None) };
	if parent.action.uuid != key_logic::UUID {
		return Ok(None);
	}
	let settings = serde_json::from_value(parent.settings.clone())?;
	let mut sequence = SEQUENCES.remove(context).map(|(_, state)| state).unwrap_or_default();
	let previous = sequence.deadline();
	let events = sequence.advance(&settings, input, Instant::now());
	let deadline = sequence.deadline().filter(|at| Some(*at) != previous);
	if sequence != Sequence::Idle {
		SEQUENCES.insert(context.clone(), sequence);
	}

	let mut changed = None;
	for event in events {
		changed = dispatch(parent, event).await?.or(changed);
	}
	if let Some(child) = changed {
		let _ = update_state(crate::APP_HANDLE.get().unwrap(), child, locks).await;
		mark_profile_stale(&context.device, locks).await?;
	}
	Ok(deadline)
}

async fn key_logic_input(context: ActionContext, input: Input, locks: &mut LocksMut<'_>) -> anyhow::Result<()> {
	if let Some(deadline) = process_input(&context, input, locks).await? {
		// Never sleep in the device event loop or with profile locks held.
		tokio::spawn(async move {
			tokio::time::sleep_until(deadline.into()).await;
			let mut locks = acquire_locks_mut().await;
			if SEQUENCES.get(&context).and_then(|state| state.deadline()) != Some(deadline) {
				return;
			}
			if let Err(error) = process_input(&context, Input::Timeout, &mut locks).await {
				log::warn!("Failed to run Key Logic action: {error}");
			}
		});
	}
	Ok(())
}

pub async fn key_down(device: &str, key: u8) -> Result<(), anyhow::Error> {
	let mut locks = acquire_locks_mut().await;
	let selected_profile = locks.device_stores.get_selected_profile(device)?;
	let context = Context {
		device: device.to_owned(),
		profile: selected_profile.to_owned(),
		controller: "Keypad".to_owned(),
		position: key,
	};

	let _ = key_moved(crate::APP_HANDLE.get().unwrap(), context.clone(), true).await;
	KEY_DOWN_TARGETS.insert((device.to_owned(), key), context.clone());

	let Some(instance) = get_slot_mut(&context, &mut locks).await? else { return Ok(()) };
	if instance.action.uuid == key_logic::UUID {
		return key_logic_input(instance.context.clone(), Input::Down, &mut locks).await;
	}
	if instance.action.plugin == "opendeck" && crate::store::profile_pages::is_navigation(&instance.action.uuid) {
		let ids = crate::store::profiles::get_device_profiles(device)?;
		let destination = crate::store::profile_pages::destination(&ids, &context.profile, &instance.action.uuid, instance.states.first().map_or("", |state| state.name.as_str()));
		if let Some(id) = destination.filter(|id| id != &context.profile) {
			crate::events::frontend::profiles::select_profile_locked(device, &id, &mut locks, false).await?;
		}
		return Ok(());
	}
	if instance.action.uuid == "opendeck.multiaction" {
		let run = multi_action(instance);
		drop(locks);
		return run.await;
	} else if instance.action.uuid == "opendeck.toggleaction" {
		let children = instance.children.as_ref().unwrap();
		if children.is_empty() {
			return Ok(());
		}
		let child = &children[instance.current_state as usize];
		send_key(child, "keyDown").await?;
	} else {
		send_key(instance, "keyDown").await?;
	}

	Ok(())
}

pub async fn key_up(device: &str, key: u8) -> Result<(), anyhow::Error> {
	let mut locks = acquire_locks_mut().await;
	let selected_profile = locks.device_stores.get_selected_profile(device)?;
	let context = Context {
		device: device.to_owned(),
		profile: selected_profile.to_owned(),
		controller: "Keypad".to_owned(),
		position: key,
	};

	let _ = key_moved(crate::APP_HANDLE.get().unwrap(), context.clone(), false).await;
	let Some((_, expected_context)) = KEY_DOWN_TARGETS.remove(&(device.to_owned(), key)) else {
		return Ok(());
	};
	if context != expected_context {
		return Ok(());
	}

	let slot = get_slot_mut(&context, &mut locks).await?;
	let Some(instance) = slot else { return Ok(()) };
	if instance.action.uuid == key_logic::UUID {
		return key_logic_input(instance.context.clone(), Input::Up, &mut locks).await;
	}
	if instance.action.plugin == "opendeck" && crate::store::profile_pages::is_navigation(&instance.action.uuid) {
		return Ok(());
	}

	if instance.action.uuid == "opendeck.toggleaction" {
		let index = instance.current_state as usize;
		let children = instance.children.as_ref().unwrap();
		if children.is_empty() {
			return Ok(());
		}
		let child = &children[index];
		send_key(child, "keyUp").await?;
		instance.current_state = ((index + 1) % instance.children.as_ref().unwrap().len()) as u16;
	} else if instance.action.uuid != "opendeck.multiaction" {
		if instance.states.len() == 2 && !instance.action.disable_automatic_states {
			instance.current_state = (instance.current_state + 1) % (instance.states.len() as u16);
		}
		send_key(instance, "keyUp").await?;
	};

	let _ = update_state(crate::APP_HANDLE.get().unwrap(), instance.context.clone(), &mut locks).await;
	mark_profile_stale(device, &mut locks).await?;

	Ok(())
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::events::PLUGIN_SOCKETS;
	use crate::shared::DEVICES;
	use serde_json::{Value, json};

	fn fixture(index: u16, uuid: &str, children: Option<Vec<ActionInstance>>) -> ActionInstance {
		serde_json::from_value(json!({
			"action": {"name": uuid, "uuid": uuid, "plugin": if children.is_some() { "opendeck" } else { "logic-test" }, "states": [{}]},
			"context": format!("logic-device.Default.Keypad.0.{index}"),
			"children": children, "states": [{}, {}], "current_state": 0, "settings": {"id": index}
		}))
		.unwrap()
	}

	#[tokio::test]
	async fn plugin_receives_only_the_selected_action_or_its_steps() {
		let device = serde_json::from_value(json!({"id":"logic-device","name":"Test","rows":1,"columns":1,"encoders":0,"type":0})).unwrap();
		DEVICES.insert("logic-device".into(), device);
		let (sender, mut receiver) = tokio::sync::mpsc::unbounded_channel();
		PLUGIN_SOCKETS.lock().await.insert("logic-test".into(), sender);
		let multi = fixture(2, "opendeck.multiaction", Some(vec![fixture(4, "first", None), fixture(5, "second", None)]));
		let mut logic = fixture(0, key_logic::UUID, Some(vec![fixture(1, "tap", None), multi, fixture(3, "hold", None)]));

		assert_eq!(dispatch(&mut logic, Dispatch::Tap(1)).await.unwrap().unwrap().index, 1);
		dispatch(&mut logic, Dispatch::Press(3)).await.unwrap();
		SEQUENCES.insert(logic.context.clone(), Sequence::Held(3));
		cancel_key_logic(&logic).await;
		assert!(!SEQUENCES.contains_key(&logic.context));
		dispatch(&mut logic, Dispatch::Press(2)).await.unwrap();
		dispatch(&mut logic, Dispatch::Release(2)).await.unwrap();

		for (id, name) in [(1, "tap"), (3, "hold"), (4, "first"), (5, "second")] {
			for event in ["keyDown", "keyUp"] {
				let message = tokio::time::timeout(Duration::from_secs(3), receiver.recv()).await.unwrap().unwrap();
				let value: Value = serde_json::from_str(message.to_text().unwrap()).unwrap();
				assert_eq!(value["event"], event);
				assert_eq!(value["action"], name);
				assert_eq!(value["context"], format!("logic-device.Default.Keypad.0.{id}"));
				assert_eq!(value["payload"]["settings"]["id"], id);
				assert_eq!(value["payload"]["isInMultiAction"], true);
				if id == 1 {
					assert_eq!(value["payload"]["state"], u8::from(event == "keyUp"));
				}
			}
		}
		assert!(receiver.try_recv().is_err());
		PLUGIN_SOCKETS.lock().await.remove("logic-test");
		DEVICES.remove("logic-device");
	}
}
