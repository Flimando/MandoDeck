<script lang="ts">
	import CaretLeft from "phosphor-svelte/lib/CaretLeft";
	import CaretRight from "phosphor-svelte/lib/CaretRight";
	import { tick } from "svelte";
	import { t } from "$lib/i18n";
	import { cataloguePage } from "$lib/pluginCatalogue";

	export let items: any[];
	export let getKey: (item: any) => string;

	let page = 0;
	let pageStart: HTMLDivElement;
	$: { items; page = 0; }
	$: current = cataloguePage(items, page);

	async function changePage(next: number, fromBottom = false) {
		page = next;
		await tick();
		if (fromBottom) {
			pageStart?.scrollIntoView({ block: "start" });
			pageStart?.focus({ preventScroll: true });
		}
	}
</script>

{#if items.length}
	<div class="pagination" bind:this={pageStart} tabindex="-1">
		<span aria-live="polite">{$t("plugin_manager.page", { start: current.start + 1, end: current.end, total: items.length })}</span>
		{#if current.pageCount > 1}
			<div class="page-buttons">
				<button class="icon-button" disabled={current.page === 0} title={$t("plugin_manager.previous")} aria-label={$t("plugin_manager.previous")} on:click={() => changePage(current.page - 1)}><CaretLeft size={18}/></button>
				<button class="icon-button" disabled={current.page === current.pageCount - 1} title={$t("plugin_manager.next")} aria-label={$t("plugin_manager.next")} on:click={() => changePage(current.page + 1)}><CaretRight size={18}/></button>
			</div>
		{/if}
	</div>
	<div class="plugin-list">
		{#each current.items as item (getKey(item))}
			<slot {item} />
		{/each}
	</div>
	{#if current.pageCount > 1 && current.items.length > 4}
		<div class="pagination footer">
			<span>{$t("plugin_manager.page", { start: current.start + 1, end: current.end, total: items.length })}</span>
			<div class="page-buttons">
				<button class="control" disabled={current.page === 0} on:click={() => changePage(current.page - 1, true)}><CaretLeft size={16}/>{$t("plugin_manager.previous")}</button>
				<button class="control" disabled={current.page === current.pageCount - 1} on:click={() => changePage(current.page + 1, true)}>{$t("plugin_manager.next")}<CaretRight size={16}/></button>
			</div>
		</div>
	{/if}
{:else}
	<p class="p-2 text-neutral-400">{$t("ui.empty")}</p>
{/if}

<style>
	.pagination { margin: 0 8px; display: flex; align-items: center; justify-content: space-between; gap: 12px; min-height: 36px; color: var(--secondary); font-size: 13px; }
	.page-buttons { display: flex; gap: 6px; align-items: center; }
	.page-buttons button { min-height: 36px; }
	.footer { padding: 10px 0; }
	.plugin-list { display: grid; grid-template-columns: repeat(auto-fit, minmax(min(284px, 100%), 1fr)); gap: 0 20px; margin: 0 8px; }
</style>
