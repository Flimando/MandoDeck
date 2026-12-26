<script lang="ts">
	import { switchProfile } from "$lib/profileOperations";
	import { inspectedInstance, inspectedParentAction, openContextMenu } from "$lib/propertyInspector";
	import type { DeviceInfo } from "$lib/DeviceInfo";
	import type { Profile } from "$lib/Profile";

	import { t } from "$lib/i18n";
	import { message } from "@tauri-apps/plugin-dialog";

	import { invoke } from "@tauri-apps/api/core";
	import type { BuildInfo } from "$lib/BuildInfo";
	import { listen } from "@tauri-apps/api/event";
	import { getCurrentWindow, LogicalSize } from "@tauri-apps/api/window";

	export let devices: { [id: string]: DeviceInfo } = {};
	export let value: string;
	export let selectedProfiles: { [id: string]: Profile } = {};

	const revisions = new Map<string, number>();
	let registered: string[] = [];
	function applyProfile(device: string, profile: Profile) {
		revisions.set(device, (revisions.get(device) ?? 0) + 1);
		if (device === value && selectedProfiles[device]?.id !== profile.id) {
			$inspectedParentAction = null;
			$inspectedInstance = null;
			$openContextMenu = null;
		}
		selectedProfiles[device] = profile;
	}
	async function reloadProfile(device: string) {
		const revision = revisions.get(device) ?? 0;
		try {
			const profile = await invoke<Profile>("get_selected_profile", { device });
			if (devices[device] && revision === (revisions.get(device) ?? 0)) applyProfile(device, profile);
		} catch (error) {
			console.warn("Could not load profile", device, error);
		}
	}
	function registerDevices(devices: Record<string, DeviceInfo>) {
		if (!value || !devices[value]) value = Object.keys(devices).sort()[0];
		for (const id of registered.filter((id) => !devices[id])) {
			revisions.set(id, (revisions.get(id) ?? 0) + 1);
			delete selectedProfiles[id];
			selectedProfiles = selectedProfiles;
		}
		registered = registered.filter((id) => !!devices[id]);
		for (const id of Object.keys(devices)) {
			if (!registered.includes(id)) {
				registered.push(id);
				void reloadProfile(id);
			}
		}
	}
	$: registerDevices(devices);

	export function reloadProfiles() {
		for (const id of Object.keys(devices)) void reloadProfile(id);
	}

	// Every native profile switch (including physical page navigation) emits the
	// committed profile while holding the profile lock. No stale get/set pairs.
	listen<{ device: string; profile: Profile }>("profile_changed", ({ payload }) => {
		if (devices[payload.device]) applyProfile(payload.device, payload.profile);
	});
	listen<{ device: string; profile: string }>("switch_profile", ({ payload }) => {
		void switchProfile(payload.device, payload.profile).catch((error) => message(String(error), { title: $t("profile_manager.label") }));
	});
	listen("rerender_images", reloadProfiles);

	let gotEvent = false;
	listen("devices", ({ payload }: { payload: { [id: string]: DeviceInfo } }) => {
		gotEvent = true;
		devices = payload;
	}).then(async () => {
		const current: { [id: string]: DeviceInfo } = await invoke("get_devices");
		if (!gotEvent) devices = current;
	});

	let buildInfo: BuildInfo | undefined;
	invoke<BuildInfo>("get_build_info").then((info) => (buildInfo = info)).catch(console.error);
	const window = getCurrentWindow();

	$: {
		if (devices[value]) {
			const effectiveCols = Math.min(Math.max(devices[value].columns, devices[value].encoders, devices[value].touchpoints), 8);
			const effectiveRows = Math.min(devices[value].rows + Math.min(devices[value].encoders, 1) + Math.min(devices[value].touchpoints, 1), 4);
			const idealWidth = effectiveCols * 132 + 416;
			const idealHeight = effectiveRows * 132 + 384 + (buildInfo?.os === "macos" ? 28 : 0);
			(async () => {
				const width = Math.min(idealWidth, screen.availWidth);
				const height = Math.min(idealHeight, screen.availHeight);
				await window.setMinSize(new LogicalSize(Math.min(width, 800), Math.min(height, 600)));
				await window.setSize(new LogicalSize(width, height));
			})();
		}
	}
</script>

{#if Object.keys(devices).length > 0}
	<div class="select-device-wrapper">
		<span aria-hidden="true">{devices[value]?.name}</span>
		<select bind:value title={devices[value]?.name} aria-label={$t("device_selector.device")}>
			<option value="" disabled selected>{$t("device_selector.choose_device")}</option>

			{#each Object.entries(devices).sort() as [id, device]}
				<option value={id}>{device.name}</option>
			{/each}
		</select>
	</div>
{/if}
