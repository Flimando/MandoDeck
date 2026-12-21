<script lang="ts">
	import { onDestroy } from "svelte";
	import { rootId, newPageId, pagesFor, pageNumber, profileFolders } from "$lib/pages";
	import { profileOperations, switchProfile } from "$lib/profileOperations";
	import type { DeviceInfo } from "$lib/DeviceInfo";
	import type { Profile } from "$lib/Profile";
	import ProfilePicker from "./ProfilePicker.svelte";
	import { t } from "$lib/i18n";

	import { invoke } from "@tauri-apps/api/core";
	import { listen } from "@tauri-apps/api/event";
	import { ask, message } from "@tauri-apps/plugin-dialog";

	export let device: DeviceInfo;
	export let profile: Profile;
	export let pages: string[] = [];
	export let ids: string[] = [];
	let loaded = false;
	let busy = false;

	$: value = rootId(profile?.id ?? "");
	$: pages = loaded && value ? pagesFor(ids, value) : [];
	$: folders = profileFolders(ids);

	export async function refresh() {
		const profiles = await invoke<string[]>("get_profiles", { device: device.id });
		ids = [...new Set(profiles)];
		loaded = true;
	}
	void refresh().catch((error) => message(String(error), { title: $t("profile_manager.label") }));
	const profileListener = listen<{ device: string; profile: Profile }>("profile_changed", ({ payload }) => {
		if (payload.device === device.id && !ids.includes(payload.profile.id)) {
			void refresh().catch((error) => message(String(error), { title: $t("profile_manager.label") }));
		}
	});
	onDestroy(() => {
		void profileListener.then((off) => off());
	});

	export async function setProfile(id: string) {
		if (!id) return false;
		try {
			// Don't skip a request for the currently displayed ID: a different
			// switch may already be queued or executing.
			await switchProfile(device.id, id);
			if (!ids.includes(id)) ids = [...ids, id];
			return true;
		} catch (error) {
			await message(String(error), { title: $t("profile_manager.label") });
			return false;
		}
	}

	export async function addPage() {
		if (!pages.length || busy) return;
		busy = true;
		try {
			await profileOperations.run(device.id, async () => {
				const current = await invoke<Profile>("get_selected_profile", { device: device.id });
				const existing = pagesFor(await invoke<string[]>("get_profiles", { device: device.id }), current.id);
				const id = newPageId(current.id, pageNumber(existing[existing.length - 1]) + 1);
				await invoke("create_page", { device: device.id, id });
			});
			await refresh();
		} catch (error) {
			await message(String(error), { title: $t("profile_manager.label") });
		} finally {
			busy = false;
		}
	}
	export async function deletePage(id: string) {
		if (id === rootId(id) || !pages.includes(id) || busy) return;
		if (!(await ask($t("pages.confirm", { n: pageNumber(id) }), { title: $t("pages.remove") }))) return;
		if (busy) return;
		busy = true;
		try {
			await profileOperations.run(device.id, () => invoke("delete_page", { device: device.id, id }));
			await refresh();
		} catch (error) {
			await message(String(error), { title: $t("profile_manager.label") });
		} finally {
			busy = false;
		}
	}
</script>

<div class="select-profile-wrapper">
	<span aria-hidden="true">{value.split("/").pop()}</span>
	<ProfilePicker {folders} {value} label={$t("profile_manager.label")} onPick={setProfile} />
</div>
