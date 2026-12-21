use super::Error;

use crate::application_watcher::APPLICATION_PROFILES;
use crate::shared::DEVICES;
use crate::shared::Profile;
use crate::store::{
	profile_pages,
	profiles::{LocksMut, acquire_locks, acquire_locks_mut, get_device_profiles, save_profile_now},
};

use tauri::{AppHandle, Emitter, Manager, command};

#[command]
pub async fn get_profiles(device: String) -> Result<Vec<String>, Error> {
	let _locks = acquire_locks().await;
	if !DEVICES.contains_key(&device) {
		return Err(Error::new("Device not found".to_owned()));
	}
	Ok(get_device_profiles(&device)?)
}

#[command]
pub async fn get_selected_profile(device: String) -> Result<crate::shared::Profile, Error> {
	let mut locks = acquire_locks_mut().await;
	if !DEVICES.contains_key(&device) {
		return Err(Error::new(format!("device {device} not found")));
	}

	let selected_profile = locks.device_stores.get_selected_profile(&device)?;
	let profile = locks.profile_stores.get_profile_store(&DEVICES.get(&device).unwrap(), &selected_profile)?;

	Ok(profile.value.clone())
}

#[derive(Clone, serde::Serialize)]
struct ProfileChanged {
	device: String,
	profile: Profile,
}

#[command]
pub async fn set_selected_profile(device: String, id: String) -> Result<(), Error> {
	let mut locks = acquire_locks_mut().await;
	// Creating ordinary profiles is legacy behavior. A missing page, however,
	// must never be recreated by a stale switch request.
	let allow_create = profile_pages::valid_new_root(&id);
	select_profile_locked(&device, &id, &mut locks, allow_create).await?;
	Ok(())
}

#[command]
pub async fn create_page(device: String, id: String) -> Result<(), Error> {
	let mut locks = acquire_locks_mut().await;
	if !DEVICES.contains_key(&device) {
		return Err(Error::new("Device not found".to_owned()));
	}
	let active = locks.device_stores.get_selected_profile(&device)?;
	let ids = get_device_profiles(&device)?;
	let root = profile_pages::root_id(&id);
	if !profile_pages::valid_id(&id)
		|| !profile_pages::page_token(&id).contains('~')
		|| root != profile_pages::root_id(&active)
		|| !ids.iter().any(|item| item == root)
		|| profile_pages::pages_for(&ids, root)
			.iter()
			.any(|item| profile_pages::page_number(item) == profile_pages::page_number(&id))
	{
		return Err(Error::new("Invalid, stale or duplicate page".to_string()));
	}
	select_profile_locked(&device, &id, &mut locks, true).await?;
	Ok(())
}

/// Shared by GUI switches, hardware page keys and application auto-switching.
/// All selection, persistence and notifications occur under the same locks.
#[allow(clippy::flat_map_identity)]
pub async fn select_profile_locked(device: &str, id: &str, locks: &mut LocksMut<'_>, allow_create: bool) -> Result<(), anyhow::Error> {
	if !profile_pages::valid_id(id) {
		return Err(anyhow::anyhow!("Invalid profile ID"));
	}
	let info = DEVICES.get(device).ok_or_else(|| anyhow::anyhow!("device {device} not found"))?.value().clone();
	if !allow_create && !get_device_profiles(device)?.iter().any(|item| item == id) {
		return Err(anyhow::anyhow!("Profile no longer exists: {id}"));
	}

	let selected = locks.device_stores.get_selected_profile(device)?;
	// Do not leave an unsaved old profile or clear the hardware until the new
	// profile is known to be usable and its selection is persisted.
	save_profile_now(device, locks).await?;
	let new_profile = {
		let store = locks.profile_stores.get_profile_store_mut(&info, id).await?;
		store.save()?;
		store.value.clone()
	};

	if selected != id {
		let old_profile = locks.profile_stores.get_profile_store(&info, &selected)?.value.clone();
		locks.device_stores.set_selected_profile(device, id.to_owned())?;
		for instance in old_profile
			.keys
			.iter()
			.flatten()
			.chain(old_profile.sliders.iter().flatten())
			.chain(old_profile.infobars.iter().flatten())
		{
			if let Some(children) = &instance.children {
				for child in children {
					let _ = crate::events::outbound::will_appear::will_disappear(child, false).await;
				}
			} else {
				let _ = crate::events::outbound::will_appear::will_disappear(instance, false).await;
			}
		}
		let _ = crate::events::outbound::devices::clear_screen(device.to_owned()).await;
		for instance in new_profile
			.keys
			.iter()
			.flatten()
			.chain(new_profile.sliders.iter().flatten())
			.chain(new_profile.infobars.iter().flatten())
		{
			if let Some(children) = &instance.children {
				for child in children {
					let _ = crate::events::outbound::will_appear::will_appear(child).await;
				}
			} else {
				let _ = crate::events::outbound::will_appear::will_appear(instance).await;
			}
		}
	}
	// The native selection is authoritative. Send the snapshot in commit order;
	// a delayed frontend get_selected_profile call cannot change the hardware.
	if let Some(window) = crate::APP_HANDLE.get().and_then(|app| app.get_webview_window("main")) {
		if let Err(error) = window.emit(
			"profile_changed",
			ProfileChanged {
				device: device.to_owned(),
				profile: new_profile,
			},
		) {
			log::warn!("Failed to notify editor about profile change: {error}");
		}
	}
	Ok(())
}

#[command]
pub async fn rename_profile_family(device: String, old_id: String, new_id: String, retain: bool) -> Result<(), Error> {
	// Application watcher acquires mapping lock before profile locks too.
	let mut mappings = APPLICATION_PROFILES.write().await;
	let mut locks = acquire_locks_mut().await;
	let info = DEVICES.get(&device).ok_or_else(|| Error::new("Device not found".to_owned()))?.value().clone();
	let active = locks.device_stores.get_selected_profile(&device)?;
	if profile_pages::root_id(&old_id) != old_id || (!retain && profile_pages::root_id(&active) == old_id) {
		return Err(Error::new("Cannot rename an active profile family".to_owned()));
	}
	let members = profile_pages::pages_for(&get_device_profiles(&device)?, &old_id);
	locks.profile_stores.change_profiles(&info, members, Some(&new_id), retain, &mut mappings).await?;
	Ok(())
}

#[command]
pub async fn delete_profile_family(device: String, id: String) -> Result<(), Error> {
	let mut mappings = APPLICATION_PROFILES.write().await;
	let mut locks = acquire_locks_mut().await;
	let info = DEVICES.get(&device).ok_or_else(|| Error::new("Device not found".to_owned()))?.value().clone();
	let active = locks.device_stores.get_selected_profile(&device)?;
	if profile_pages::root_id(&id) != id || profile_pages::root_id(&active) == id {
		return Err(Error::new("Cannot delete the active profile family".to_owned()));
	}
	let members = profile_pages::pages_for(&get_device_profiles(&device)?, &id);
	locks.profile_stores.change_profiles(&info, members, None, false, &mut mappings).await?;
	Ok(())
}

#[command]
pub async fn delete_page(device: String, id: String) -> Result<(), Error> {
	let mut mappings = APPLICATION_PROFILES.write().await;
	let mut locks = acquire_locks_mut().await;
	let info = DEVICES.get(&device).ok_or_else(|| Error::new("Device not found".to_owned()))?.value().clone();
	let active = locks.device_stores.get_selected_profile(&device)?;
	let ids = get_device_profiles(&device)?;
	if !profile_pages::valid_id(&id) || profile_pages::root_id(&id) == id || !ids.contains(&id) {
		return Err(Error::new("Page no longer exists or is the root page".to_owned()));
	}
	if active == id {
		let target = profile_pages::destination(&ids, &id, "opendeck.page.previous", "")
			.filter(|target| target != &id)
			.ok_or_else(|| Error::new("No other page available".to_owned()))?;
		select_profile_locked(&device, &target, &mut locks, false).await?;
	}
	locks.profile_stores.change_profiles(&info, vec![id], None, false, &mut mappings).await?;
	Ok(())
}

pub async fn rerender_images(app: &AppHandle) -> Result<(), anyhow::Error> {
	let window = app.get_webview_window("main").unwrap();
	window.emit("rerender_images", ())?;
	Ok(())
}
