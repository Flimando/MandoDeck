<script lang="ts">
	import type { Action } from "$lib/Action";
	import type { Context } from "$lib/Context";
	import type { DeviceInfo } from "$lib/DeviceInfo";
	import { actionLabel } from "$lib/actionLabel";
	import { t } from "$lib/i18n";
	import { pageAction, pageKeys } from "$lib/pages";
	import { getWebserverUrl } from "$lib/ports";
	import { copiedItem, inspectedInstance } from "$lib/propertyInspector";
	import { localisations } from "$lib/settings";
	import { PRODUCT_NAME } from "$lib/singletons";
	import ActionIcon from "./ActionIcon.svelte";
	import { invoke } from "@tauri-apps/api/core";
	import CaretDown from "phosphor-svelte/lib/CaretDown";
	import ListBullets from "phosphor-svelte/lib/ListBullets";
	import MagnifyingGlass from "phosphor-svelte/lib/MagnifyingGlass";
	import Plus from "phosphor-svelte/lib/Plus";
	import Square from "phosphor-svelte/lib/Square";
	import SquaresFour from "phosphor-svelte/lib/SquaresFour";

	export let device: DeviceInfo | undefined;
	export let target: Context | null;
	export let parentUuid: string | undefined;
	export let assign: (action: Action) => void;

	let controller = "Keypad";
	$: deviceId = device?.id;
	$: if (deviceId) {
		const selected = $inspectedInstance;
		if (typeof selected === "string") {
			const [id, , type] = selected.split(".");
			controller = id === deviceId ? type : "Keypad";
		} else controller = selected?.device === deviceId ? selected.controller : "Keypad";
	}
	$: showFilters = device && (device.encoders || device.infobars) && !parentUuid;
	$: filter = parentUuid ? "Keypad" : showFilters ? controller : null;
	let search: HTMLInputElement;

	function toggleAll() {
		collapsed = allClosed ? new Set() : new Set(filteredCategories.map(([name]) => name));
	}
	$: allClosed = filteredCategories.every(([name]) => collapsed.has(name));

	let categories: { [name: string]: { icon?: string; actions: Action[] } } = {};
	let groups: typeof categories;
	const navigation = "opendeck.pageNavigation";
	let initialized = false;
	let plugins: any[] = [];
	export async function reload() {
		categories = await invoke("get_categories");
		if (!initialized) {
			collapsed = new Set(Object.keys(categories).filter((name) => name !== PRODUCT_NAME));
			initialized = true;
		}
		plugins = await invoke("list_plugins");
	}

	let collapsed = new Set<string>();
	reload();
	let query: string = "";
	let filteredCategories: [string, { icon?: string; actions: Action[] }][] = [];
	$: groups = { ...categories, [navigation]: { actions: pageKeys.map((key) => pageAction(key, $t("pages." + key))) } };
	$: {
		const lowerCaseQuery = query.toLowerCase().trim();
		const rank = (name: string) => (name === PRODUCT_NAME ? 0 : name === navigation ? 1 : 2);
		filteredCategories = Object.entries(groups)
			.sort((a, b) => rank(a[0]) - rank(b[0]) || a[0].localeCompare(b[0]))
			.map(([categoryName, { icon, actions }]): [string, { icon?: string; actions: Action[] }] => {
				if (filter) actions = actions.filter((action) => action.controllers.includes(filter));
				if (parentUuid && categoryName === navigation) actions = [];
				if (parentUuid)
					actions = actions.filter((action) =>
						parentUuid === "opendeck.multiaction"
							? action.supported_in_multi_actions
							: !["opendeck.multiaction", "opendeck.toggleaction"].includes(action.uuid),
					);
				if (!(categoryName === navigation ? $t("pages.title") : categoryName).toLowerCase().includes(lowerCaseQuery)) {
					actions = actions.filter(
						(action) => action.name.toLowerCase().includes(lowerCaseQuery) || $actionLabel(action).toLowerCase().includes(lowerCaseQuery),
					);
				}
				return [categoryName, { icon, actions }];
			})
			.filter(([_, { actions }]) => actions.length > 0);
	}

	function handleListKeydown(event: KeyboardEvent) {
		if (!["ArrowUp", "ArrowDown", "Home", "End"].includes(event.key)) return;
		const list = event.currentTarget as HTMLElement;
		const items = Array.from(list.querySelectorAll("[role='option']"));
		const currentIndex = items.indexOf(event.target as Element);
		if (currentIndex == -1) return;

		event.preventDefault();

		let newIndex = currentIndex;
		switch (event.key) {
			case "ArrowDown":
				newIndex = Math.min(currentIndex + 1, items.length - 1);
				break;
			case "ArrowUp":
				newIndex = Math.max(currentIndex - 1, 0);
				break;
			case "Home":
				newIndex = 0;
				break;
			case "End":
				newIndex = items.length - 1;
				break;
		}

		if (newIndex == currentIndex) return;
		(items[currentIndex] as HTMLElement).tabIndex = -1;
		(items[newIndex] as HTMLElement).tabIndex = 0;
		(items[newIndex] as HTMLElement).focus();
	}

	function handleListFocusin(event: FocusEvent) {
		const list = event.currentTarget as HTMLElement;
		const items = Array.from(list.querySelectorAll("[role='option']"));
		const index = items.indexOf(event.target as Element);
		if (index == -1) return;
		for (let i = 0; i < items.length; i++) {
			(items[i] as HTMLElement).tabIndex = i == index ? 0 : -1;
		}
	}
</script>

<svelte:window
	on:keydown={(e) => {
		if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "f" && !document.querySelector("dialog[open]")) {
			e.preventDefault();
			search.focus();
			search.select();
		}
	}}
/>
<aside aria-label={$t("ui.actions")}>
	<header>
		<label class="search"
			><MagnifyingGlass size={18} /><input
				bind:this={search}
				bind:value={query}
				aria-label={$t("action_list.search_placeholder")}
				placeholder={$t("action_list.search_placeholder")}
				type="search"
				spellcheck="false"
			/></label
		>
		<button
			class="icon-button"
			disabled={!!query.trim() || !filteredCategories.length}
			title={$t(allClosed ? "ui.expand" : "ui.collapse")}
			aria-label={$t(allClosed ? "ui.expand" : "ui.collapse")}
			on:click={toggleAll}><ListBullets size={21} /></button
		>
	</header>
	{#if showFilters}
		<div class="filters">
			<button aria-pressed={controller === "Keypad"} on:click={() => (controller = "Keypad")}><Square size={16} />{$t("ui.keys")}</button>
			{#if device?.encoders}<button aria-pressed={controller === "Encoder"} on:click={() => (controller = "Encoder")}>
					<svg width="16" height="16" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.4" aria-hidden="true"
						><circle cx="8" cy="8" r="6" /><path d="M8 8l4-4" /></svg
					>{$t("ui.dials")}</button
				>{/if}
			{#if device?.infobars}<button aria-pressed={controller === "Infobar"} on:click={() => (controller = "Infobar")}>Infobar</button>{/if}
		</div>
	{/if}
	<span id="action-list-hint" class="sr-only">{$t("action_list.hint")}</span>
	<div class="grow overflow-auto select-none pb-3">
		{#each filteredCategories as [name, { icon, actions }] (name)}
			{@const label = name === navigation ? $t("pages.title") : name}
			<details
				open={query.trim() ? true : !collapsed.has(name)}
				on:toggle={(e) => {
					if (!query.trim()) {
						if (e.currentTarget.open) collapsed.delete(name);
						else collapsed.add(name);
						collapsed = collapsed;
					}
				}}
			>
				<summary>
					<CaretDown size={15} />
					{#if name === navigation}
						<svg width="20" height="20" viewBox="0 0 20 20" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" aria-hidden="true">
							<rect x="6" y="2" width="12" height="12" rx="2" /><path d="M2 6v10q0 2 2 2h10" />
						</svg>
					{:else if icon || (actions[0] && plugins.find((x) => x.id == actions[0].plugin) && groups[name].actions.every((x) => x.plugin == actions[0].plugin))}
						<img
							src={icon
								? !icon.startsWith("opendeck/")
									? getWebserverUrl(icon)
									: icon.replace("opendeck", "")
								: getWebserverUrl(plugins.find((x) => x.id == actions[0].plugin).icon)}
							alt=""
							class="size-5 rounded"
						/>
					{:else}<SquaresFour size={20} />{/if}<span>{label}</span>
				</summary>
				<div role="listbox" aria-label={label} aria-describedby="action-list-hint" tabindex="-1" on:keydown={handleListKeydown} on:focusin={handleListFocusin}>
					{#each actions as action, i (action.uuid)}
						{@const canAdd = target && action.controllers.includes(target.controller)}
						{@const name = $actionLabel(action)}
						<div
							class="action"
							class:assignable={canAdd}
							draggable="true"
							title={$localisations?.[action.plugin]?.[action.uuid]?.Tooltip ?? action.tooltip}
							role="option"
							aria-selected="false"
							tabindex={i == 0 ? 0 : -1}
							aria-label={name}
							on:click={() => canAdd && assign(action)}
							on:dragstart={(event) => {
								if (!event.dataTransfer) return;
								event.dataTransfer.effectAllowed = "copy";
								for (const type of action.controllers) event.dataTransfer.setData("opendeck-" + type.toLowerCase(), "1");
								event.dataTransfer.setData("action", JSON.stringify(action));
							}}
							on:keydown={(event) => {
								if (canAdd && (event.key === "Enter" || event.key === " ")) {
									event.preventDefault();
									if (!event.repeat) assign(action);
								}
								if ((event.ctrlKey || event.metaKey) && event.key == "c") {
									copiedItem.set({ type: "action", action });
								}
							}}
						>
							<ActionIcon {action} {controller} />
							<span>{name}</span>
							{#if canAdd}<span class="add"><Plus size={16} /></span>{/if}
						</div>
					{/each}
				</div>
			</details>
		{:else}<p role="status" class="p-4 text-center text-neutral-400">{$t("ui.empty")}</p>{/each}
	</div>
</aside>

<style>
	aside {
		width: clamp(228px, 24vw, 328px);
		display: flex;
		flex-direction: column;
		background: var(--sidebar);
		border-left: 1px solid var(--line);
		flex: none;
	}
	header,
	.filters {
		display: flex;
		align-items: center;
		gap: 8px;
		padding: 16px 12px 12px 16px;
	}
	.search {
		font-size: 13px;
		flex: 1;
		height: 32px;
		background: #3b3b3b;
		border-color: transparent;
	}
	.search:focus-within {
		border-color: var(--signal);
	}
	@media (max-width: 990px) {
		header {
			gap: 4px;
			padding-inline: 10px 6px;
		}
	}
	.filters {
		padding: 0 16px 10px;
	}
	.filters button {
		flex: 1;
		display: flex;
		gap: 6px;
		align-items: center;
		justify-content: center;
		border-radius: 20px;
		font-size: 13px;
		color: var(--secondary);
		min-height: 28px;
	}
	.filters button[aria-pressed="true"] {
		background: var(--raised);
		color: white;
	}
	summary,
	.action {
		display: flex;
		align-items: center;
		gap: 12px;
		font-size: 13px;
		padding: 6px 16px;
		min-height: 39px;
	}
	summary {
		font-weight: 600;
		min-height: 46px;
		gap: 10px;
	}
	summary::-webkit-details-marker {
		display: none;
	}
	summary span,
	.action span:first-of-type {
		flex: 1;
		overflow-wrap: anywhere;
	}
	summary :global(svg:first-child) {
		color: var(--muted);
	}
	details:not([open]) summary :global(svg:first-child) {
		transform: rotate(-90deg);
	}
	details {
		border-bottom: 1px solid var(--line);
	}
	[role="listbox"] {
		background: var(--well);
		padding: 4px 0;
	}
	.action {
		cursor: grab;
		padding-left: 41px;
		color: var(--secondary);
	}
	.action :global(svg),
	.action :global(img),
	summary :global(svg) {
		flex-shrink: 0;
	}
	.action :global(svg),
	.action :global(img),
	.action span {
		pointer-events: none;
	}
	.add {
		visibility: hidden;
	}
	.assignable:hover .add,
	.assignable:focus-visible .add {
		visibility: visible;
	}
	.action:active {
		cursor: grabbing;
	}
	summary:hover,
	.action:hover,
	.filters button:hover {
		background: var(--raised);
		color: white;
	}
	.action:focus-visible,
	summary:focus-visible {
		outline-offset: -2px;
	}
</style>
