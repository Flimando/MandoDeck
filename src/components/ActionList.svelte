<script lang="ts">
	import CaretDown from "phosphor-svelte/lib/CaretDown";
	import SquaresFour from "phosphor-svelte/lib/SquaresFour";

	import type { Action } from "$lib/Action";

	import MagnifyingGlass from "phosphor-svelte/lib/MagnifyingGlass";

	import { t } from "$lib/i18n";
	import { getWebserverUrl } from "$lib/ports";
	import { copiedItem } from "$lib/propertyInspector";
	import { localisations } from "$lib/settings";
	import { PRODUCT_NAME } from "$lib/singletons";

	import { invoke } from "@tauri-apps/api/core";

	let categories: { [name: string]: { icon?: string; actions: Action[] } } = {};
	let plugins: any[] = [];
	export async function reload() {
		categories = await invoke("get_categories");
		plugins = await invoke("list_plugins");
	}
	reload();

	let collapsed = new Set<string>();
	let query: string = "";
	let filteredCategories: [string, { icon?: string; actions: Action[] }][] = [];
	$: {
		let lowerCaseQuery = query.toLowerCase().trim();
		filteredCategories = Object.entries(categories)
			.sort((a, b) => (a[0] == PRODUCT_NAME ? -1 : b[0] == PRODUCT_NAME ? 1 : a[0].localeCompare(b[0])))
			.map(([categoryName, { icon, actions }]): [string, { icon?: string; actions: Action[] }] => {
				if (!categoryName.toLowerCase().includes(lowerCaseQuery)) {
					actions = actions.filter(
						(action) =>
							action.name.toLowerCase().includes(lowerCaseQuery) ||
							$localisations?.[action.plugin]?.[action.uuid]?.Name?.toLowerCase().includes(lowerCaseQuery),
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

<aside>
	<header>
		<h2>{$t("ui.actions")}</h2>
		<label class="search"
			><MagnifyingGlass size={18} /><input
				bind:value={query}
				aria-label={$t("action_list.search_placeholder")}
				placeholder={$t("action_list.search_placeholder")}
				type="search"
				spellcheck="false"
			/></label
		>
	</header>
	<span id="action-list-hint" class="sr-only">{$t("action_list.hint")}</span>
	<div class="grow overflow-auto select-none px-2 pb-3">
		{#each filteredCategories as [name, { icon, actions }] (name)}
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
					{#if icon || (actions[0] && plugins.find((x) => x.id == actions[0].plugin) && categories[name].actions.every((x) => x.plugin == actions[0].plugin))}
						<img
							src={icon
								? !icon.startsWith("opendeck/")
									? getWebserverUrl(icon)
									: icon.replace("opendeck", "")
								: getWebserverUrl(plugins.find((x) => x.id == actions[0].plugin).icon)}
							alt=""
							class="size-5 rounded"
						/>
					{:else}<SquaresFour size={20} />{/if}<span>{name}</span><small>{actions.length}</small><CaretDown size={16} />
				</summary>
				<div role="listbox" aria-label={name} aria-describedby="action-list-hint" tabindex="-1" on:keydown={handleListKeydown} on:focusin={handleListFocusin}>
					{#each actions as action, i}
						<div
							class="action"
							draggable="true"
							title={$localisations?.[action.plugin]?.[action.uuid]?.Tooltip ?? action.tooltip}
							role="option"
							aria-selected="false"
							tabindex={i == 0 ? 0 : -1}
							aria-label={$localisations?.[action.plugin]?.[action.uuid]?.Name ?? action.name}
							on:dragstart={(event) => {
								if (!event.dataTransfer) return;
								event.dataTransfer.effectAllowed = "copy";
								event.dataTransfer.setData("action", JSON.stringify(action));
							}}
							on:keydown={(event) => {
								if ((event.ctrlKey || event.metaKey) && event.key == "c") {
									copiedItem.set({ type: "action", action });
								}
							}}
						>
							<img
								src={!action.icon.startsWith("opendeck/") ? getWebserverUrl(action.icon) : action.icon.replace("opendeck", "")}
								alt=""
								class="size-7 rounded-md pointer-events-none"
								loading="lazy"
							/>
							<span class="text-neutral-400">{$localisations?.[action.plugin]?.[action.uuid]?.Name ?? action.name}</span>
						</div>
					{/each}
				</div>
			</details>
		{:else}<p role="status" class="p-4 text-neutral-400">{$t("ui.empty")}</p>{/each}
	</div>
</aside>

<style>
	aside {
		width: clamp(244px, 26vw, 320px);
		display: flex;
		flex-direction: column;
		background: var(--panel);
		border-left: 1px solid var(--line);
		flex: none;
	}
	header {
		padding: 16px;
	}
	h2 {
		font-size: 16px;
		font-weight: 500;
		margin-bottom: 12px;
	}
	summary,
	.action {
		display: flex;
		align-items: center;
		gap: 8px;
		padding: 6px 8px;
		min-height: 40px;
		border-radius: 8px;
		cursor: pointer;
	}
	summary {
		font-weight: 500;
		background: var(--raised);
		margin-bottom: 4px;
	}
	summary::-webkit-details-marker {
		display: none;
	}
	summary span,
	.action span {
		flex: 1;
		overflow-wrap: anywhere;
	}
	summary small {
		color: var(--muted);
	}
	details:not([open]) summary :global(svg:last-child) {
		transform: rotate(-90deg);
	}
	details {
		margin-bottom: 8px;
	}
	.action {
		cursor: grab;
		padding-left: 16px;
		gap: 12px;
	}
	.action:active {
		cursor: grabbing;
		background: var(--selected);
	}
	/* One drag grip per row without mounting an icon component for each action. */
	.action::after {
		content: "";
		width: 3px;
		height: 3px;
		border-radius: 50%;
		background: currentColor;
		color: var(--muted);
		margin-right: 6px;
		box-shadow:
			0 -5px,
			0 5px,
			5px 0,
			5px -5px,
			5px 5px;
		opacity: 0.5;
	}
	summary:hover,
	.action:hover {
		background: var(--hover);
	}
	.action:focus-visible,
	summary:focus-visible {
		outline-offset: -2px;
	}
</style>
