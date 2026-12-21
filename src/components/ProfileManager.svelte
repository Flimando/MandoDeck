<script lang="ts">
	import { onDestroy } from "svelte";
	import { rootId, pageId, pagesFor, pageNumber } from "$lib/pages";

	import X from "phosphor-svelte/lib/X";

	import type { DeviceInfo } from "$lib/DeviceInfo";
	import type { Profile } from "$lib/Profile";

	import Browsers from "phosphor-svelte/lib/Browsers";
	import Copy from "phosphor-svelte/lib/Copy";
	import FloppyDisk from "phosphor-svelte/lib/FloppyDisk";
	import Pencil from "phosphor-svelte/lib/Pencil";
	import Trash from "phosphor-svelte/lib/Trash";
	import Popup from "./Popup.svelte";

	import { t } from "$lib/i18n";
	import { inspectedInstance, inspectedParentAction, openContextMenu } from "$lib/propertyInspector";

	import { invoke } from "@tauri-apps/api/core";
	import { listen } from "@tauri-apps/api/event";
	import { ask, message } from "@tauri-apps/plugin-dialog";

	export let device: DeviceInfo;
	export let profile: Profile;
	export let pages: string[] = [];
	let ids: string[] = [];
	let loaded = false;
	let switchSeq = 0;
	let showPopup = false;
	let nameInput: HTMLInputElement;
	let renamingProfile: string | null = null;
	let renameInput: HTMLInputElement;
	let newId = "";
	$: if (renameInput) renameInput.focus();

	$: value = rootId(profile?.id ?? "");
	$: pages = loaded && value ? pagesFor(ids, value) : [];
	$: roots = ids.filter((id) => id === rootId(id));
	$: folders = groupProfiles(roots);
	function groupProfiles(roots: string[]) {
		const groups: Record<string, string[]> = Object.create(null);
		for (const id of roots) {
			const folder = id.includes("/") ? id.split("/")[0] : "";
			(groups[folder] ??= []).push(id);
		}
		return groups;
	}
	async function refresh() {
		const profiles = await invoke<string[]>("get_profiles", { device: device.id });
		ids = [...new Set(profiles)];
		loaded = true;
	}
	refresh();

	export function openManager() {
		showPopup = true;
	}
	export async function setProfile(id: string) {
		if (!id || id === profile?.id) return;
		const seq = ++switchSeq;
		try {
			await invoke("set_selected_profile", { device: device.id, id });
			const selected = await invoke<Profile>("get_selected_profile", { device: device.id });
			if (seq !== switchSeq) return;
			$inspectedParentAction = null;
			$inspectedInstance = null;
			$openContextMenu = null;
			profile = selected;
			if (!ids.includes(id)) ids = [...ids, id];
		} catch (error) {
			await message(String(error), { title: $t("profile_manager.label") });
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

	async function deleteProfile(id: string) {
		if (id === value || !(await ask($t("pages.deleteProfile", { id }), { title: $t("profile_manager.delete") }))) return;
		if (id === value) return;
		for (const item of pagesFor(ids, id).reverse()) {
			await invoke("delete_profile", { device: device.id, profile: item });
		}
		for (const devices of Object.values(applicationProfiles)) {
			if (devices[device.id] === id) delete devices[device.id];
		}
		applicationProfiles = applicationProfiles;
		await refresh();
	}

	function taken(id: string) {
		return ids.some((item) => rootId(item).toLowerCase() === id.toLowerCase());
	}
	async function renameFamily(oldId: string, newId: string, retain: boolean) {
		if (taken(newId)) {
			await message($t("profile_manager.rename.exists", { id: newId }), { title: $t("profile_manager.rename.failed") });
			return;
		}
		const moved: [string, string][] = [];
		try {
			for (const source of pagesFor(ids, oldId)) {
				const destination = pageId(newId, pageNumber(source));
				await invoke("rename_profile", { device: device.id, oldId: source, newId: destination, retain });
				moved.push([source, destination]);
			}
			if (!retain) {
				for (const devices of Object.values(applicationProfiles)) {
					if (devices[device.id] === oldId) devices[device.id] = newId;
				}
				applicationProfiles = applicationProfiles;
				renamingProfile = null;
			}
		} catch (error) {
			for (const [source, destination] of moved.reverse()) {
				if (retain) await invoke("delete_profile", { device: device.id, profile: destination });
				else await invoke("rename_profile", { device: device.id, oldId: destination, newId: source, retain: false });
			}
			await message(String(error), { title: $t("profile_manager.rename.failed") });
		} finally {
			await refresh();
		}
	}

	function saveRenamedProfile(oldId: string) {
		if (!renameInput.reportValidity() || !newId.trim()) return;
		if (newId === oldId) renamingProfile = null;
		else renameFamily(oldId, newId, false);
	}

	function duplicateProfile(id: string) {
		const base = id + $t("profile_manager.duplicate.suffix");
		let name = base;
		let counter = 1;
		while (taken(name)) name = base + " " + ++counter;
		renameFamily(id, name, true);
	}

	let showApplicationManager: boolean = false;
	let applications: string[];
	let applicationProfiles: { [appName: string]: { [device: string]: string } };
	(async () => {
		applications = await invoke("get_applications");
		applicationProfiles = await invoke("get_application_profiles");
	})();
	const appListener = listen("applications", ({ payload }: { payload: string[] }) => (applications = payload));
	onDestroy(() => {
		appListener.then((off) => off());
	});
	let applicationsAddAppName: string = "opendeck_select_application";
	let applicationsAddProfile: string = "opendeck_select_profile";
	$: {
		if (applicationsAddAppName != "opendeck_select_application" && applicationsAddProfile != "opendeck_select_profile") {
			applicationProfiles[applicationsAddAppName] ||= {};
			applicationProfiles[applicationsAddAppName][device.id] = applicationsAddProfile;
			applicationsAddAppName = "opendeck_select_application";
			applicationsAddProfile = "opendeck_select_profile";
		}
	}
	$: {
		if (applicationProfiles) {
			applicationProfiles = Object.fromEntries(
				Object.entries(applicationProfiles).filter(([_, devices]) => Object.values(devices).filter((v) => v).length != 0),
			);
			invoke("set_application_profiles", { value: applicationProfiles });
		}
	}
</script>

<div class="select-profile-wrapper">
	<span aria-hidden="true">{value?.split("/").pop() ?? ""}</span>
	<select
		{value}
		on:change={(event) => {
			const id = event.currentTarget.value;
			event.currentTarget.value = value;
			if (id === "opendeck_edit_profiles") openManager();
			else setProfile(id);
		}}
		title={value}
		aria-label={$t("profile_manager.label")}
	>
		{#each Object.entries(folders).sort() as [id, profiles]}
			{#if id && profiles.length}
				<optgroup label={id}>
					{#each profiles.sort() as profile}
						<option value={profile}>{profile.split("/")[1]}</option>
					{/each}
				</optgroup>
			{:else}
				{#each profiles.sort() as profile}
					<option value={profile}>{profile}</option>
				{/each}
			{/if}
		{/each}
		<option value="opendeck_edit_profiles">{$t("profile_manager.edit")}</option>
	</select>
</div>

<svelte:window
	on:keydown={(event) => {
		if (event.key == "Escape") {
			if (showPopup || showApplicationManager) event.preventDefault();
			if (showApplicationManager) showApplicationManager = false;
			else if (renamingProfile) renamingProfile = null;
			else showPopup = false;
		}
	}}
/>

<Popup show={showPopup} label="{device.name} {$t('profile_manager.profiles')}">
	<svelte:fragment slot="header">
		<button class="close-button" on:click={() => (showPopup = false)} aria-label={$t("settings.close")}><X size={18} /></button>
		<h2>{$t("profile_manager.label")} <span class="ml-2 text-sm text-neutral-400">{device.name}</span></h2>
	</svelte:fragment>

	<form
		class="flex gap-2 mb-4"
		on:submit|preventDefault={() => {
			if (!nameInput.value.trim()) return;
			if (taken(nameInput.value)) {
				message($t("profile_manager.rename.exists", { id: nameInput.value }), { title: $t("profile_manager.label") });
				return;
			}
			setProfile(nameInput.value);
			nameInput.value = "";
			showPopup = false;
		}}
	>
		<input
			bind:this={nameInput}
			pattern="[a-zA-Z0-9_ ]+(\/[a-zA-Z0-9_ ]+)?"
			class="grow p-2 text-neutral-300 invalid:text-red-400 bg-neutral-700 border-l border-y border-neutral-600 rounded-l-lg"
			placeholder={$t("profile_manager.create.placeholder")}
			aria-label={$t("profile_manager.create.label")}
		/>

		<button type="submit" class="primary">{$t("profile_manager.create")}</button>
		<button type="button" class="control" on:click={() => (showApplicationManager = true)} aria-label={$t("profile_manager.application_profiles")}>
			<Browsers size={18} />{$t("profile_manager.application_profiles")}
		</button>
	</form>

	<div class="profiles">
		{#each Object.entries(folders).sort() as [id, profiles]}
			{#if id && profiles.length}
				<h4 class="py-2 font-medium text-neutral-400">{id}</h4>
			{/if}
			{#each profiles.sort() as profile}
				{@const count = pagesFor(ids, profile).length}
				<div class="profile" class:chosen={profile == value} class:ml-6={id} class:pl-2={id}>
					<input
						type="radio"
						checked={profile === value}
						on:change={() => setProfile(profile)}
						value={profile}
						disabled={renamingProfile == profile}
						id={`profile-${encodeURIComponent(profile)}`}
						aria-label={id ? profile.split("/")[1] : profile}
					/>
					{#if profile == renamingProfile}
						<!-- prettier-ignore -->
						<input
							bind:this={renameInput}
							bind:value={newId}
							pattern="[a-zA-Z0-9_ ]+(\/[a-zA-Z0-9_ ]+)?"
							class="grow px-2 py-1 text-neutral-300 invalid:text-red-400 bg-neutral-700 rounded"
							placeholder={$t("profile_manager.create.placeholder")}
							on:keydown={(e) => {
								if (e.key === "Enter") saveRenamedProfile(profile);
							}}
						/>
						<button class="icon-button" on:click={() => saveRenamedProfile(profile)} title={$t("profile_manager.save")} aria-label={$t("profile_manager.save")}>
							<FloppyDisk size="18" class="text-green-500" />
						</button>
					{:else}
						<label class="grow text-neutral-400" for={`profile-${encodeURIComponent(profile)}`}>{id ? profile.split("/")[1] : profile}</label>
						<small class="text-neutral-500" title={$t("pages.title")}>{count} {$t(count === 1 ? "pages.single" : "pages.title")}</small>
						<button
							class="icon-button"
							on:click={() => duplicateProfile(profile)}
							title={$t("profile_manager.duplicate")}
							aria-label={$t("profile_manager.duplicate")}
						>
							<Copy size="18" class="text-neutral-400" />
						</button>
						{#if profile === value}
							<div class="w-[72px]"></div>
						{:else}
							<button
								class="icon-button"
								on:click={() => (renamingProfile = newId = profile)}
								title={$t("profile_manager.rename")}
								aria-label={$t("profile_manager.rename")}
							>
								<Pencil size="18" class="text-neutral-400" />
							</button>
							<button
								class="icon-button"
								on:click={() => deleteProfile(profile)}
								title={$t("profile_manager.delete")}
								aria-label={$t("profile_manager.delete")}
							>
								<Trash size="18" class="text-neutral-400" />
							</button>
						{/if}
					{/if}
				</div>
			{/each}
		{/each}
	</div>
</Popup>

<Popup show={showApplicationManager} label={$t("profile_manager.application_profiles")}>
	<svelte:fragment slot="header">
		<button class="close-button" on:click={() => (showApplicationManager = false)} aria-label={$t("settings.close")}><X size={18} /></button>
		<h2>{$t("profile_manager.application_profiles")}</h2>
		<p>{device.name}</p>
		<span class="text-sm text-neutral-400">{$t("profile_manager.application_profiles.hint.1")}</span>
		<span class="text-sm text-neutral-400">{$t("profile_manager.application_profiles.hint.2")}</span>
	</svelte:fragment>

	<table class="w-full text-neutral-300 profiles">
		{#each Object.entries(applicationProfiles).sort( (a, b) => (a[0] == "opendeck_default" ? -1 : b[0] == "opendeck_default" ? 1 : a[0].localeCompare(b[0])), ) as [appName, devices]}
			{#if devices[device.id]}
				<tr class="h-12">
					<td>{appName == "opendeck_default" ? $t("profile_manager.default_profile") : appName}:</td>
					<td class="select-wrapper">
						<select
							bind:value={applicationProfiles[appName][device.id]}
							class="w-full"
							aria-label={$t("profile_manager.application_profiles.aria", {
								name: appName == "opendeck_default" ? $t("profile_manager.default_profile") : appName,
							})}
						>
							{#each Object.entries(folders) as [id, profiles]}
								{#if id && profiles.length}
									<optgroup label={id}>
										{#each profiles as profile}
											<option value={profile}>{profile.split("/")[1]}</option>
										{/each}
									</optgroup>
								{:else}
									{#each profiles as profile}
										<option value={profile}>{profile}</option>
									{/each}
								{/if}
							{/each}
							<option disabled>──────────</option>
							<option value={undefined}>{$t("profile_manager.remove_application")}</option>
						</select>
					</td>
				</tr>
			{/if}
		{/each}
		<tr class="h-12">
			<td class="w-48 select-wrapper">
				<select bind:value={applicationsAddAppName} class="w-full" aria-label={$t("profile_manager.select_application")}>
					<option selected disabled value="opendeck_select_application">{$t("profile_manager.select_application.placeholder")}</option>
					{#if !applicationProfiles["opendeck_default"] || !applicationProfiles["opendeck_default"][device.id]}
						<option value="opendeck_default">{$t("profile_manager.default_profile")}</option>
						{#if applications.filter((appName) => !applicationProfiles[appName] || !applicationProfiles[appName][device.id]).length > 0}
							<option disabled>──────────</option>
						{/if}
					{/if}
					{#each applications as appName}
						{#if !applicationProfiles[appName] || !applicationProfiles[appName][device.id]}
							<option value={appName}>{appName}</option>
						{/if}
					{/each}
				</select>
			</td>
			<td class="w-96 select-wrapper">
				<select bind:value={applicationsAddProfile} class="w-full" aria-label={$t("profile_manager.select_profile")}>
					<option selected disabled value="opendeck_select_profile">{$t("profile_manager.select_profile.placeholder")}</option>
					{#each Object.entries(folders) as [id, profiles]}
						{#if id && profiles.length}
							<optgroup label={id}>
								{#each profiles as profile}
									<option value={profile}>{profile.split("/")[1]}</option>
								{/each}
							</optgroup>
						{:else}
							{#each profiles as profile}
								<option value={profile}>{profile}</option>
							{/each}
						{/if}
					{/each}
				</select>
			</td>
		</tr>
	</table>
</Popup>

<style>
	.profile {
		display: flex;
		align-items: center;
		gap: 8px;
		padding: 8px 12px;
		border-radius: 8px;
	}
	.profile:hover,
	tr:hover {
		background: var(--raised);
	}
	.profile.chosen {
		background: var(--selected);
	}
	.chosen label {
		color: var(--signal);
	}
	label {
		overflow-wrap: anywhere;
		cursor: pointer;
	}
	td:first-child {
		padding-right: 16px;
	}
	td:first-child::after {
		right: 28px;
	}
	tr {
		border-bottom: 1px solid var(--line);
	}
</style>
