<script lang="ts">
	import { destination, pageKey } from "$lib/pages";
	import type { Context } from "$lib/Context";
	import type { DeviceInfo } from "$lib/DeviceInfo";
	import type { Profile } from "$lib/Profile";

	import { t } from "$lib/i18n";
	import { profileManager } from "$lib/singletons";

	import { invoke } from "@tauri-apps/api/core";
	import { listen } from "@tauri-apps/api/event";
	import { getCurrentWindow, LogicalSize } from "@tauri-apps/api/window";

	export let devices: { [id: string]: DeviceInfo } = {};
	export let value: string;
	export let selectedProfiles: { [id: string]: Profile } = {};

	let registered: string[] = [];
	$: {
		if (!value || !devices[value]) value = Object.keys(devices).sort()[0];
		for (const [id, device] of Object.entries(devices)) {
			if (!registered.includes(id)) {
				(async () => {
					let profile: Profile = await invoke("get_selected_profile", { device: device.id });
					selectedProfiles[id] = profile;
					await invoke("set_selected_profile", { device: id, id: profile.id });
				})();
				registered.push(id);
			}
		}
	}

	export function reloadProfiles() {
		registered = [];
	}

	async function switchProfile(device: string, id: string) {
		if (device === value && $profileManager) {
			await $profileManager.setProfile(id);
		} else {
			await invoke("set_selected_profile", { device, id });
			selectedProfiles[device] = await invoke("get_selected_profile", { device });
		}
	}
	listen<{ device: string; profile: string }>("switch_profile", ({ payload }) => switchProfile(payload.device, payload.profile));

	// Physical and virtual key presses share this event, including on background devices.
	const navigating = new Set<string>();
	listen<{ context: Context; pressed: boolean }>("key_moved", async ({ payload: { context, pressed } }) => {
		const { device, position, controller } = context;
		const active = selectedProfiles[device];
		if (!pressed || controller !== "Keypad" || active?.id !== context.profile || navigating.has(device)) return;
		const instance = active.keys[position];
		if (!instance || !pageKey(instance.action.uuid)) return;
		navigating.add(device);
		try {
			const ids = await invoke<string[]>("get_profiles", { device });
			const id = destination(ids, active.id, instance);
			if (id && id !== active.id && selectedProfiles[device]?.id === active.id) await switchProfile(device, id);
		} finally {
			navigating.delete(device);
		}
	});

	(async () => (devices = await invoke("get_devices")))();
	listen("devices", ({ payload }: { payload: { [id: string]: DeviceInfo } }) => (devices = payload));

	let buildInfo: string;
	(async () => (buildInfo = await invoke("get_build_info")))();
	const window = getCurrentWindow();

	$: {
		if (devices[value]) {
			const effectiveCols = Math.min(Math.max(devices[value].columns, devices[value].encoders, devices[value].touchpoints), 8);
			const effectiveRows = Math.min(devices[value].rows + Math.min(devices[value].encoders, 1) + Math.min(devices[value].touchpoints, 1), 4);
			const idealWidth = effectiveCols * 132 + 416;
			const idealHeight = effectiveRows * 132 + 384 + (buildInfo?.split("</summary>")[0]?.includes("darwin") ? 28 : 0);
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
