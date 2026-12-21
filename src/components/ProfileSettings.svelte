<script lang="ts">
	import { onDestroy, tick } from "svelte";
	import { invoke } from "@tauri-apps/api/core";
	import { listen } from "@tauri-apps/api/event";
	import { ask, message } from "@tauri-apps/plugin-dialog";
	import Browsers from "phosphor-svelte/lib/Browsers";
	import CaretDown from "phosphor-svelte/lib/CaretDown";
	import Check from "phosphor-svelte/lib/Check";
	import Copy from "phosphor-svelte/lib/Copy";
	import Folder from "phosphor-svelte/lib/Folder";
	import Pencil from "phosphor-svelte/lib/Pencil";
	import Plus from "phosphor-svelte/lib/Plus";
	import Trash from "phosphor-svelte/lib/Trash";
	import X from "phosphor-svelte/lib/X";
	import { t } from "$lib/i18n";
	import { rootId, pageId, pagesFor, pageNumber, profileFolders } from "$lib/pages";
	import type { DeviceInfo } from "$lib/DeviceInfo";
	import type { Profile } from "$lib/Profile";
	import type ProfileManager from "./ProfileManager.svelte";
	import ProfilePicker from "./ProfilePicker.svelte";

	export let device: DeviceInfo;
	export let profile: Profile;
	export let ids: string[];
	export let manager: ProfileManager;

	$: value = rootId(profile.id);
	$: folders = profileFolders(ids);

	let editing: string | null = null;
	let draft = "";
	let nameInput: HTMLInputElement;
	let trigger: HTMLButtonElement;
	let busy = false;
	let loaded = false;
	let applications: string[] = [];
	type Mappings = Record<string, Record<string, string>>;
	let applicationProfiles: Mappings = {};
	let app = "";
	let target = "";
	$: available = ["opendeck_default", ...applications].filter((name) => !applicationProfiles[name]?.[device.id]);
	$: assigned = Object.keys(applicationProfiles)
		.filter((name) => applicationProfiles[name][device.id])
		.sort((a, b) => (a === "opendeck_default" ? -1 : b === "opendeck_default" ? 1 : a.localeCompare(b)));

	const appListener = listen<string[]>("applications", ({ payload }) => (applications = payload));
	onDestroy(() => {
		appListener.then((off) => off());
	});

	async function load() {
		[applications, applicationProfiles] = await Promise.all([invoke<string[]>("get_applications"), invoke<Mappings>("get_application_profiles")]);
		loaded = true;
	}
	load().catch((error) => message(String(error), { title: $t("profile_manager.application_profiles") }));

	async function run(operation: () => Promise<unknown>) {
		if (busy || !loaded) return;
		const focused = document.activeElement;
		busy = true;
		try {
			await operation();
		} catch (error) {
			await message(String(error), { title: $t("ui.profiles") });
		} finally {
			busy = false;
			await tick();
			if (document.activeElement === document.body && focused instanceof HTMLElement && focused.isConnected) focused.focus();
		}
	}

	async function saveMappings(next: Mappings) {
		const filtered = Object.fromEntries(Object.entries(next).filter(([, devices]) => Object.keys(devices).length));
		await invoke("set_application_profiles", { value: filtered });
		applicationProfiles = filtered;
	}
	async function map(name: string, id: string) {
		const next = structuredClone(applicationProfiles);
		if (id) next[name] = { ...next[name], [device.id]: id };
		else delete next[name][device.id];
		await saveMappings(next);
	}
	async function updateMappings(previous: string, id?: string) {
		const next = structuredClone(applicationProfiles);
		let changed = false;
		for (const devices of Object.values(next)) {
			if (devices[device.id] !== previous) continue;
			if (id) devices[device.id] = id;
			else delete devices[device.id];
			changed = true;
		}
		if (changed) await saveMappings(next);
	}

	async function beginEdit(id: string, button: HTMLButtonElement) {
		trigger = button;
		editing = draft = id;
		await tick();
		nameInput?.focus();
		nameInput?.select();
	}
	async function cancelEdit() {
		editing = null;
		await tick();
		trigger?.focus();
	}
	async function submit() {
		const id = draft.trim();
		if (!id || editing === null) return;
		if (editing === id) return cancelEdit();
		if (taken(id)) {
			await message($t("profile_manager.rename.exists", { id }), { title: $t("ui.profiles") });
			return;
		}
		if (editing) {
			if (editing !== value) await renameFamily(editing, id, false);
		} else if (await manager.setProfile(id)) editing = null;
	}
	async function deleteProfile(id: string) {
		if (id === value || !(await ask($t("pages.deleteProfile", { id }), { title: $t("profile_manager.delete") }))) return;
		if (id === value) return;
		try {
			for (const item of pagesFor(ids, id).reverse()) {
				await invoke("delete_profile", { device: device.id, profile: item });
			}
			if (target === id) target = "";
			await updateMappings(id);
		} finally {
			await manager.refresh();
		}
	}

	function taken(id: string) {
		return ids.some((item) => rootId(item).toLowerCase() === id.toLowerCase());
	}
	async function renameFamily(oldId: string, newId: string, retain: boolean) {
		const moved: [string, string][] = [];
		try {
			for (const source of pagesFor(ids, oldId)) {
				const destination = pageId(newId, pageNumber(source));
				await invoke("rename_profile", { device: device.id, oldId: source, newId: destination, retain });
				moved.push([source, destination]);
			}
			if (!retain) {
				await updateMappings(oldId, newId);
				if (target === oldId) target = newId;
				editing = null;
			}
		} catch (error) {
			for (const [source, destination] of moved.reverse()) {
				if (retain) await invoke("delete_profile", { device: device.id, profile: destination });
				else await invoke("rename_profile", { device: device.id, oldId: destination, newId: source, retain: false });
			}
			await message(String(error), { title: $t("profile_manager.rename.failed") });
		} finally {
			await manager.refresh();
		}
	}

	function duplicateProfile(id: string) {
		const base = id + $t("profile_manager.duplicate.suffix");
		let name = base;
		let counter = 1;
		while (taken(name)) name = base + " " + ++counter;
		return renameFamily(id, name, true);
	}
</script>

<svelte:window
	on:keydown|capture={(event) => {
		if (editing !== null && event.key === "Escape") {
			event.preventDefault();
			if (!busy) cancelEdit();
		}
	}}
/>

<fieldset disabled={!loaded || busy}>
	<div class="device">
		<span>{device.name}</span>
		<button class="control" disabled={editing !== null} on:click={(e) => beginEdit("", e.currentTarget)}>
			<Plus size={16} />{$t("profile_manager.new")}
		</button>
	</div>
	{#if editing !== null}
		<form class="editor" on:submit|preventDefault={() => run(submit)}>
			<label for="profile-name">{editing ? $t("profile_manager.rename") : $t("profile_manager.create.label")}</label>
			<input
				id="profile-name"
				bind:this={nameInput}
				bind:value={draft}
				pattern="[a-zA-Z0-9_ ]+(\/[a-zA-Z0-9_ ]+)?"
				required
				placeholder={$t("profile_manager.create.placeholder")}
			/>
			<button class="primary" type="submit" disabled={!draft.trim()}>{$t(editing ? "profile_manager.save" : "profile_manager.create")}</button>
			<button class="icon-button" type="button" title={$t("profile_manager.cancel")} aria-label={$t("profile_manager.cancel")} on:click={cancelEdit}
				><X size={17} /></button
			>
		</form>
	{/if}
	{#each folders as [folder, profiles]}
		{#if folder}
			<h4><Folder size={17} />{folder}</h4>
		{/if}
		{#each profiles as id (id)}
			{@const count = pagesFor(ids, id).length}
			<div class="profile" class:nested={folder} class:chosen={id === value}>
				<button
					class="choose"
					aria-pressed={id === value}
					title={id}
					disabled={editing !== null}
					on:click={() => id !== value && run(() => manager.setProfile(id))}
				>
					<span class="check"
						>{#if id === value}<Check size={17} weight="bold" />{/if}</span
					>
					<span>{id.split("/").pop()}</span>
				</button>
				<small>{count} {$t(count === 1 ? "pages.single" : "pages.title")}</small>
				<button
					class="icon-button"
					title={$t("profile_manager.duplicate")}
					aria-label={$t("profile_manager.duplicate")}
					disabled={editing !== null}
					on:click={() => run(() => duplicateProfile(id))}><Copy size={17} /></button
				>
				<button
					class="icon-button"
					title={$t("profile_manager.rename")}
					aria-label={$t("profile_manager.rename")}
					disabled={id === value || editing !== null}
					on:click={(e) => beginEdit(id, e.currentTarget)}><Pencil size={17} /></button
				>
				<button
					class="icon-button remove"
					title={$t("profile_manager.delete")}
					aria-label={$t("profile_manager.delete")}
					disabled={id === value || editing !== null}
					on:click={() => run(() => deleteProfile(id))}><Trash size={17} /></button
				>
			</div>
		{/each}
	{/each}
	<details
		on:toggle={({ currentTarget }) => {
			if (currentTarget.open) currentTarget.scrollIntoView({ block: "nearest" });
		}}
	>
		<summary><Browsers size={19} />{$t("profile_manager.application_profiles")}<CaretDown size={16} /></summary>
		<p>{$t("profile_manager.application_profiles.hint.2")}</p>
		{#each assigned as name (name)}
			{@const label = name === "opendeck_default" ? $t("profile_manager.default_profile") : name}
			<div class="mapping">
				<span>{label}</span>
				<div class="select-wrapper">
					<ProfilePicker
						{folders}
						value={applicationProfiles[name][device.id]}
						label={$t("profile_manager.application_profiles.aria", { name: label })}
						onPick={(id) => run(() => map(name, id))}
					/>
				</div>
				<button
					class="icon-button remove"
					title={$t("profile_manager.remove_application")}
					aria-label={$t("profile_manager.remove_application")}
					on:click={() => run(() => map(name, ""))}><Trash size={17} /></button
				>
			</div>
		{/each}
		<form
			class="mapping"
			on:submit|preventDefault={() =>
				run(async () => {
					if (!available.includes(app) || !target) return;
					await map(app, target);
					app = target = "";
				})}
		>
			<div class="select-wrapper">
				<select aria-label={$t("profile_manager.select_application")} bind:value={app}>
					<option value="" disabled>{$t("profile_manager.select_application.placeholder")}</option>
					{#each available as name}<option value={name}>{name === "opendeck_default" ? $t("profile_manager.default_profile") : name}</option>{/each}
				</select>
			</div>
			<div class="select-wrapper">
				<ProfilePicker
					{folders}
					value={target}
					label={$t("profile_manager.select_profile")}
					placeholder={$t("profile_manager.select_profile.placeholder")}
					onPick={(id) => (target = id)}
				/>
			</div>
			<button
				class="icon-button"
				type="submit"
				title={$t("profile_manager.save")}
				aria-label={$t("profile_manager.save")}
				disabled={!available.includes(app) || !target}><Plus size={19} /></button
			>
		</form>
		<p>{$t("profile_manager.application_profiles.hint.1")}</p>
	</details>
</fieldset>

<style>
	fieldset {
		min-width: 0;
	}
	.device,
	.profile,
	.choose,
	.editor,
	summary,
	h4 {
		display: flex;
		align-items: center;
	}
	.device {
		justify-content: space-between;
		gap: 12px;
		color: var(--secondary);
		margin-bottom: 12px;
	}
	.device span,
	.choose span:last-child,
	h4,
	.mapping span {
		overflow-wrap: anywhere;
	}
	.device button {
		color: var(--ink);
		flex: none;
	}
	.editor {
		gap: 8px;
		margin: 12px 0;
	}
	.editor input {
		flex: 1;
	}
	h4 {
		font-size: 13px;
		font-weight: 500;
		color: var(--secondary);
		gap: 8px;
		padding: 16px 10px 6px;
	}
	.profile {
		padding: 4px 8px;
		min-height: 46px;
		border-radius: var(--radius);
	}
	.profile.nested {
		padding-left: 28px;
	}
	.profile:hover {
		background: var(--raised);
	}
	.profile.chosen {
		background: var(--selected);
	}
	.choose {
		flex: 1;
		text-align: left;
		gap: 9px;
		min-height: 36px;
		min-width: 0;
	}
	.check {
		width: 18px;
		flex: none;
		color: var(--signal);
	}
	.chosen .choose {
		font-weight: 600;
	}
	small {
		color: var(--secondary);
		margin: 0 20px 0 12px;
		font-size: 12px;
	}
	.remove:hover:enabled {
		color: var(--danger);
	}
	.profile button:disabled {
		pointer-events: none;
	}
	.profile .icon-button:disabled {
		opacity: 0.28;
	}
	details {
		scroll-margin-bottom: 14px;
		border-top: 1px solid var(--edge);
		margin-top: 16px;
	}
	summary {
		cursor: pointer;
		gap: 10px;
		font-weight: 600;
		padding: 12px 4px;
		list-style: none;
	}
	summary::-webkit-details-marker {
		display: none;
	}
	summary :global(svg:last-child) {
		margin-left: auto;
		color: var(--secondary);
	}
	details:not([open]) summary :global(svg:last-child) {
		transform: rotate(-90deg);
	}
	p {
		color: var(--secondary);
		font-size: 13px;
		margin-bottom: 12px;
	}
	.mapping {
		display: grid;
		grid-template-columns: minmax(0, 1fr) minmax(0, 1fr) 32px;
		align-items: center;
		gap: 12px;
		margin: 10px 0;
	}
</style>
