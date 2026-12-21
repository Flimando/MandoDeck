<script lang="ts">
	import { onDestroy } from "svelte";
	import ArrowsClockwise from "phosphor-svelte/lib/ArrowsClockwise";
	import ArrowsCounterClockwise from "phosphor-svelte/lib/ArrowsCounterClockwise";
	import CursorClick from "phosphor-svelte/lib/CursorClick";
	import { invoke } from "@tauri-apps/api/core";
	import type { ActionInstance } from "$lib/ActionInstance";
	import type { DeviceInfo } from "$lib/DeviceInfo";
	import { profileFolders } from "$lib/pages";
	import { profileOperations } from "$lib/profileOperations";
	import { storedTarget, type ProfileField } from "$lib/switchProfile";
	import { t } from "$lib/i18n";
	import ProfilePicker from "./ProfilePicker.svelte";

	export let instance: ActionInstance;
	export let device: DeviceInfo;
	export let devices: Record<string, DeviceInfo>;
	export let onSaved: (updated: ActionInstance) => void;

	let ids: string[] = [];
	let loading = true;
	let busy = false;
	let loadError = false;
	let error = "";
	let revision = 0;
	let alive = true;
	let loadedDevice = "";
	let loadedConnection = false;

	$: settings = instance.settings;
	$: targetDevice = storedTarget(settings, "device", device.id);
	$: encoder = instance.context.split(".")[2] === "Encoder";
	$: deviceIds = Object.keys(devices).sort((a, b) => devices[a].name.localeCompare(devices[b].name) || a.localeCompare(b));
	$: deviceNames = Object.fromEntries(deviceIds.map((id) => [id, deviceIds.filter((other) => devices[other].name === devices[id].name).length > 1 ? devices[id].name + " (" + id + ")" : devices[id].name]));
	$: connected = !!devices[targetDevice];
	$: folders = profileFolders(ids);
	$: available = folders.flatMap(([, items]) => items);
	$: if (targetDevice !== loadedDevice || connected !== loadedConnection) {
		loadedDevice = targetDevice;
		loadedConnection = connected;
		void refresh(targetDevice, connected);
	}
	$: fields = encoder ? ["profile", "anticlockwise", "clockwise"] as const : ["profile"] as const;

	onDestroy(() => {
		alive = false;
		revision++;
	});

	async function refresh(id: string, availableDevice: boolean, quiet = false) {
		const sequence = ++revision;
		loadError = false;
		if (!availableDevice) {
			ids = [];
			loading = false;
			return;
		}
		if (!quiet) loading = true;
		try {
			const list = await invoke<string[]>("get_profiles", { device: id });
			if (alive && sequence === revision) ids = [...new Set(list)];
		} catch {
			if (alive && sequence === revision) {
				ids = [];
				loadError = true;
			}
		} finally {
			if (alive && sequence === revision) loading = false;
		}
	}

	async function save(field: "device" | ProfileField, value: string) {
		if (busy || (field === "device" && value === targetDevice)) return;
		busy = true;
		error = "";
		const context = instance.context;
		const destinationDevice = field === "device" ? value : targetDevice;
		try {
			const updated = await profileOperations.run(device.id, () =>
				invoke<ActionInstance>("set_switch_profile_target", {
					context,
					targetDevice: destinationDevice,
					field,
					target: field === "device" ? null : value,
				}),
			);
			// Persist even if the user switches away while a write is pending.
			onSaved(updated);
			if (alive && instance.context === context) instance = updated;
		} catch (reason) {
			if (alive) error = String(reason);
		} finally {
			if (alive) busy = false;
		}
	}
</script>

<div class="switch-settings" aria-busy={busy || loading}>
	<div class="field">
		<span class="field-label">{$t("device_selector.device")}</span>
		<ProfilePicker
			folders={[["", deviceIds]]}
			value={targetDevice}
			names={{ ...deviceNames, ...(!connected ? { [targetDevice]: targetDevice + " (" + $t("switch_profile.unavailable") + ")" } : {}) }}
			label={$t("device_selector.device")}
			disabled={busy || !deviceIds.length}
			onPick={(id) => save("device", id)}
		/>
	</div>
	{#each fields as field}
		{@const value = storedTarget(settings, field, "Default")}
		{@const missing = connected && !loading && !loadError && !available.includes(value)}
		{@const label = field === "profile" ? (encoder ? $t("switch_profile.press") : $t("profile_manager.label")) : $t("switch_profile." + field)}
		<div class="field">
			<span class="field-label">
				{#if encoder}
					{#if field === "profile"}<CursorClick size={16} />{:else if field === "anticlockwise"}<ArrowsCounterClockwise size={16} />{:else}<ArrowsClockwise size={16} />{/if}
				{/if}
				{label}
			</span>
			<ProfilePicker
				{folders}
				{value}
				names={missing ? { [value]: value + " (" + $t("switch_profile.unavailable") + ")" } : undefined}
				{label}
				disabled={busy || !connected || loading || loadError || !available.length}
				placeholder={$t("profile_manager.select_profile.placeholder")}
				onOpen={() => void refresh(targetDevice, connected, true)}
				onPick={(id) => save(field, id)}
			/>
		</div>
	{/each}
	{#if loading}<p role="status">{$t("switch_profile.loading")}</p>
	{:else if !connected}<p role="status">{$t("switch_profile.disconnected")}</p>
	{:else if loadError}<p role="status">{$t("switch_profile.load_failed")} <button type="button" class="retry" on:click={() => refresh(targetDevice, connected)}>{$t("switch_profile.retry")}</button></p>
	{:else if !loading && !available.length}<p role="status">{$t("switch_profile.empty")}</p>
	{/if}
	{#if error}<p class="error" role="alert">{$t("switch_profile.save_failed")}: {error}</p>{/if}
</div>

<style>
	.switch-settings {
		display: grid;
		gap: 9px;
		width: 100%;
		max-width: 760px;
		padding: 6px 24px 18px;
		margin: 0 auto;
	}
	.field { display: grid; grid-template-columns: minmax(100px, 26%) minmax(0, 1fr); align-items: center; gap: 12px; }
	.field-label { color: var(--secondary); display: flex; align-items: center; gap: 7px; font-size: 13px; font-weight: 500; }
	p { margin: 0; color: var(--secondary); font-size: 13px; overflow-wrap: anywhere; }
	.error { color: var(--danger); }
	.retry { color: var(--signal); text-decoration: underline; }
	@media (max-width: 460px) { .switch-settings { padding: 6px 14px 14px; } .field { grid-template-columns: 1fr; gap: 4px; } }
</style>
