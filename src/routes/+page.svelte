<script lang="ts">
	import type { Action } from "$lib/Action";
	import type { DeviceInfo } from "$lib/DeviceInfo";
	import type { Profile } from "$lib/Profile";
	import { locale, t } from "$lib/i18n";
	import { pageNumber } from "$lib/pages";
	import { initPortBase } from "$lib/ports";
	import { inspectedInstance, inspectedParentAction } from "$lib/propertyInspector";
	import { actionList, deviceSelector, profileManager } from "$lib/singletons";
	import { wheelScroll } from "$lib/wheelScroll";
	import ActionList from "../components/ActionList.svelte";
	import DeviceSelector from "../components/DeviceSelector.svelte";
	import DeviceView from "../components/DeviceView.svelte";
	import NoDevicesDetected from "../components/NoDevicesDetected.svelte";
	import ParentActionView from "../components/ParentActionView.svelte";
	import PluginManager from "../components/PluginManager.svelte";
	import ProfileManager from "../components/ProfileManager.svelte";
	import PropertyInspectorView from "../components/PropertyInspectorView.svelte";
	import SettingsView from "../components/SettingsView.svelte";
	import Plus from "phosphor-svelte/lib/Plus";
	import ProfileSettings from "../components/ProfileSettings.svelte";

	let devices: { [id: string]: DeviceInfo } = {};
	let selectedDevice: string;
	let selectedProfiles: { [id: string]: Profile } = {};

	initPortBase();
	$: document.documentElement.lang = $locale.replace("_", "-");

	let pages: string[] = [];
	let ids: string[] = [];
	let views: Record<string, DeviceView> = {};
	let parent: ParentActionView;
	$: device = devices[selectedDevice];
	$: profile = selectedProfiles[selectedDevice];
	$: selected =
		$inspectedInstance && typeof $inspectedInstance === "object" && $inspectedInstance.device === selectedDevice && $inspectedInstance.profile === profile?.id
			? $inspectedInstance
			: null;
	$: rootAction = $inspectedParentAction && profile?.keys[$inspectedParentAction.position];
	$: parentAction = $inspectedParentAction?.nested ? rootAction?.children?.find((item) => item.context === $inspectedParentAction?.nested) : rootAction;
	$: if (
		$inspectedParentAction &&
		($inspectedParentAction.device !== selectedDevice || $inspectedParentAction.profile !== profile?.id || !parentAction?.children)
	) {
		inspectedParentAction.set(null);
		inspectedInstance.set(null);
	}
	$: target = $inspectedParentAction ?? selected;
	function assign(action: Action) {
		if ($inspectedParentAction) parent?.addAction(action);
		else if (selected) views[selectedDevice]?.assign(action, selected);
	}
	function revealActive(node: HTMLElement, active: boolean) {
		function reveal(current: boolean) {
			if (current) node.scrollIntoView({ block: "nearest", inline: "nearest" });
		}
		reveal(active);
		return { update: reveal };
	}
</script>

<svelte:window on:dragover={(event) => event.preventDefault()} on:drop={(event) => event.preventDefault()} />

<div use:wheelScroll class="flex flex-row h-screen">
	<div class="flex flex-col grow min-w-0">
		<nav class="toolbar" class:hidden={$inspectedParentAction}>
			<div class="selectors">
				<DeviceSelector bind:devices bind:value={selectedDevice} bind:selectedProfiles bind:this={$deviceSelector} />
				{#key selectedDevice}
					{#if selectedDevice && devices[selectedDevice]}
						<ProfileManager
							bind:ids
							bind:pages
							bind:device={devices[selectedDevice]}
							bind:profile={selectedProfiles[selectedDevice]}
							bind:this={$profileManager}
						/>
					{/if}
				{/key}
			</div>

			<div class="tools">
				<PluginManager />
				<SettingsView>
					{#if device && profile && $profileManager}
						{#key device.id}
							<ProfileSettings {device} {ids} {profile} manager={$profileManager} />
						{/key}
					{:else}
						<p class="text-neutral-400">{$t("no_devices_detected.title")}</p>
					{/if}
				</SettingsView>
			</div>
		</nav>

		{#if Object.keys(devices).length > 0 && selectedProfiles}
			{#if $inspectedParentAction && parentAction}
				{#key parentAction.context}
					<ParentActionView bind:this={parent} parent={parentAction} bind:profile={selectedProfiles[selectedDevice]} />
				{/key}
			{/if}

			{#each Object.entries(devices) as [id, device]}
				{#if device && selectedProfiles[id]}
					<DeviceView bind:this={views[id]} bind:device bind:profile={selectedProfiles[id]} bind:selectedDevice />
				{/if}
			{/each}

			{#if selectedProfiles[selectedDevice]}
				{#if !$inspectedParentAction}
					<nav class="profiles" aria-label={$t("pages.title")}>
						<span>{$t("pages.title")}</span>
						<div class="numbers">
							{#each pages as id (id)}
								<button
									use:revealActive={id === profile.id}
									title={$t("pages.page", { n: pageNumber(id) })}
									aria-label={$t("pages.page", { n: pageNumber(id) })}
									on:contextmenu|preventDefault={() => $profileManager?.deletePage(id)}
									on:keydown={(e) => {
										if (e.key === "Delete") $profileManager?.deletePage(id);
									}}
									aria-current={id === profile.id ? "page" : undefined}
									on:click={() => $profileManager?.setProfile(id)}>{pageNumber(id)}</button
								>
							{/each}
						</div>
						<button aria-label={$t("pages.add")} title={$t("pages.add")} disabled={!pages.length} on:click={() => $profileManager?.addPage()}
							><Plus size={15} weight="bold" /></button
						>
					</nav>
				{/if}
				<PropertyInspectorView
					{devices}
					edit={(controller, position) => views[selectedDevice]?.edit(controller, position)}
					{pages}
					bind:device={devices[selectedDevice]}
					bind:profile={selectedProfiles[selectedDevice]}
				/>
			{/if}
		{:else}
			<NoDevicesDetected />
		{/if}
	</div>

	<ActionList bind:this={$actionList} {device} {target} {assign} parentUuid={parentAction?.action.uuid} />
</div>

<style>
	.toolbar:not(.hidden),
	.tools,
	.profiles,
	.numbers {
		display: flex;
		align-items: center;
	}
	.toolbar {
		justify-content: space-between;
		align-items: flex-start;
		padding: clamp(16px, 3.8vh, 40px) clamp(28px, 4vw, 72px) 6px;
		flex: none;
	}
	.selectors {
		display: flex;
		flex-direction: column;
		align-items: flex-start;
		min-width: 0;
	}
	.tools {
		gap: 5px;
		margin-left: 16px;
	}
	.profiles {
		margin: clamp(6px, 1.8vh, 20px) auto clamp(16px, 3.6vh, 42px);
		max-width: 75%;
		font-size: 13px;
		color: var(--muted);
	}
	.profiles span {
		margin-right: 12px;
	}
	.numbers {
		overflow-x: auto;
		scrollbar-width: none;
		background: var(--raised);
		border-radius: 16px 0 0 16px;
	}
	.profiles button {
		display: grid;
		place-items: center;
		min-width: 36px;
		height: 24px;
		padding-inline: 5px;
		border-radius: 16px;
		outline-offset: -2px;
	}
	.profiles > button {
		background: var(--raised);
		border-radius: 0 16px 16px 0;
	}
	.profiles button:hover {
		background: var(--hover);
		color: white;
	}
	.profiles button[aria-current] {
		background: #d3d3d3;
		color: #202020;
		font-weight: 600;
	}
	@media (max-height: 660px) {
		.toolbar {
			padding-block: 12px 0;
		}
		.profiles {
			margin-block: 4px 14px;
		}
	}
</style>
