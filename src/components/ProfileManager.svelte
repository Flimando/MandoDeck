<script lang="ts">
	import { onDestroy } from "svelte";
	import { rootId, pageId, pagesFor, pageNumber, profileFolders } from "$lib/pages";
	import type { DeviceInfo } from "$lib/DeviceInfo";
	import type { Profile } from "$lib/Profile";
	import ProfilePicker from "./ProfilePicker.svelte";
	import { t } from "$lib/i18n";
	import { inspectedInstance, inspectedParentAction, openContextMenu } from "$lib/propertyInspector";

	import { invoke } from "@tauri-apps/api/core";
	import { listen } from "@tauri-apps/api/event";
	import { ask, message } from "@tauri-apps/plugin-dialog";

	export let device: DeviceInfo;
	export let profile: Profile;
	export let pages: string[] = [];
	export let ids: string[] = [];
	let loaded = false;
	let switchSeq = 0;

	$: value = rootId(profile?.id ?? "");
	$: pages = loaded && value ? pagesFor(ids, value) : [];
	$: folders = profileFolders(ids);

	export async function refresh() {
		const profiles = await invoke<string[]>("get_profiles", { device: device.id });
		ids = [...new Set(profiles)];
		loaded = true;
	}
	refresh();

	export async function setProfile(id: string) {
		if (!id || id === profile?.id) return false;
		const seq = ++switchSeq;
		try {
			await invoke("set_selected_profile", { device: device.id, id });
			const selected = await invoke<Profile>("get_selected_profile", { device: device.id });
			if (seq !== switchSeq) return false;
			$inspectedParentAction = null;
			$inspectedInstance = null;
			$openContextMenu = null;
			profile = selected;
			if (!ids.includes(id)) ids = [...ids, id];
			return true;
		} catch (error) {
			await message(String(error), { title: $t("profile_manager.label") });
			return false;
		}
	}

	export function addPage() {
		if (pages.length) return setProfile(pageId(value, pageNumber(pages[pages.length - 1]) + 1));
	}
	export async function deletePage(id: string) {
		if (id === rootId(id) || !pages.includes(id)) return;
		if (!(await ask($t("pages.confirm", { n: pageNumber(id) }), { title: $t("pages.remove") }))) return;
		if (!pages.includes(id)) return;
		if (profile.id === id) await setProfile(pages[pages.indexOf(id) - 1]);
		if (profile.id !== id) {
			await invoke("delete_profile", { device: device.id, profile: id });
			await refresh();
		}
	}

	const rerender = listen("rerender_images", async () => {
		const seq = switchSeq;
		const selected = await invoke<Profile>("get_selected_profile", { device: device.id });
		if (seq === switchSeq) profile = selected;
	});
	onDestroy(() => {
		switchSeq++;
		rerender.then((off) => off());
	});
</script>

<div class="select-profile-wrapper">
	<span aria-hidden="true">{value.split("/").pop()}</span>
	<ProfilePicker {folders} {value} label={$t("profile_manager.label")} onPick={setProfile} />
</div>
