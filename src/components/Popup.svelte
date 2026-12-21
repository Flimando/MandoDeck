<script lang="ts">
	import { onMount } from "svelte";
	export let show = false;
	export let label = "";
	export let width = 840;
	let dialog: HTMLDialogElement;
	onMount(() => () => dialog?.close());
	$: if (dialog) {
		if (show && !dialog.open) dialog.showModal();
		if (!show && dialog.open) dialog.close();
	}
</script>

<dialog bind:this={dialog} aria-label={label} style:width={width + "px"} on:cancel={(event) => event.preventDefault()}>
	{#if show}
		{#if $$slots.header}<header><slot name="header" /></header>{/if}
		<div class="body"><slot /></div>
	{/if}
</dialog>

<style>
	dialog {
		margin: auto;
		padding: 0;
		background: var(--panel);
		color: var(--ink);
		border: 1px solid var(--edge);
		border-radius: 9px;
		max-width: calc(100vw - 40px);
		max-height: calc(100vh - 40px);
		box-shadow: 0 20px 64px #0006;
	}
	dialog[open] {
		display: flex;
		flex-direction: column;
	}
	dialog::backdrop {
		background: #0008;
	}
	header {
		padding: 12px 20px;
		background: #323232;
		border-bottom: 1px solid var(--line);
	}
	header :global(h2) {
		font-size: 18px;
		font-weight: 500;
		line-height: 32px;
		margin: 0;
	}
	.body {
		overflow: auto;
		padding: 20px;
	}
</style>
