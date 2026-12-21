<script lang="ts">
	export let icon: string;
	export let name: string;
	export let subtitle: string;
	export let actionable = true;
	import { t } from "$lib/i18n";
	export let disconnected: boolean = false;
	export let action: () => void;
	export let actionLabel: string = "";
	export let secondaryAction: (() => void) | undefined = undefined;
	export let secondaryActionLabel: string = "";
</script>

<div class="plugin">
	<img src={icon} class:opacity-75={disconnected} alt="" width="44" height="44" loading="lazy" decoding="async" />
	<div class="plugin-name grow min-w-0 wrap-anywhere text-neutral-400">
		<p class="font-medium text-neutral-300">{name}</p>
		<slot name="subtitle">{subtitle}</slot>
		{#if disconnected}<span class="text-yellow-400">{$t("ui.offline")}</span>{/if}
	</div>
	{#if secondaryAction}<button class="icon-button" title={secondaryActionLabel} on:click={secondaryAction} aria-label={secondaryActionLabel}
			><slot name="secondary" /></button
		>{/if}
	{#if actionable}<button class="icon-button" title={actionLabel} on:click={action} aria-label={actionLabel}><slot /></button>{/if}
</div>

<style>
	.plugin {
		display: flex;
		align-items: center;
		gap: 8px;
		border-bottom: 1px solid var(--line);
		padding: 12px 0;
		font-size: 13px;
	}
	.plugin:hover {
		background: var(--raised);
	}
	.plugin-name { min-width: 0; }
	.plugin :global(button.icon-button) { transition: none; }
	p {
		font-size: 14px;
	}
	img {
		width: 44px;
		height: 44px;
		flex: none;
		object-fit: contain;
		border-radius: 8px;
		margin-right: 4px;
	}
</style>
