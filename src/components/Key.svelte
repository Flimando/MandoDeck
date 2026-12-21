<script lang="ts">
	import type { ActionInstance } from "$lib/ActionInstance";
	import type { ActionState } from "$lib/ActionState";
	import type { Context } from "$lib/Context";
	import type { CopiedItem } from "$lib/propertyInspector";

	import Clipboard from "phosphor-svelte/lib/Clipboard";
	import Copy from "phosphor-svelte/lib/Copy";
	import Pencil from "phosphor-svelte/lib/Pencil";
	import Trash from "phosphor-svelte/lib/Trash";
	import InstanceEditor from "./InstanceEditor.svelte";

	import { t } from "$lib/i18n";
	import { actionLabel } from "$lib/actionLabel";

	import { copiedItem, inspectedInstance, inspectedParentAction, openContextMenu } from "$lib/propertyInspector";
	import { CanvasLock, renderImage } from "$lib/rendererHelper";
	import { settings } from "$lib/settings";

	import { invoke } from "@tauri-apps/api/core";
	import { listen } from "@tauri-apps/api/event";
	import { onDestroy, tick } from "svelte";

	export let context: Context | null;
	export let label: string = "";
	export let tabindex: number = 0;
	export let role: string = "gridcell";

	// One-way binding for slot data.
	export let inslot: ActionInstance | null;
	let slot: ActionInstance | null;
	let lastInslot: ActionInstance | null | undefined;
	const update = (inslot: ActionInstance | null) => {
		if (inslot === lastInslot) return;
		if (inslot && context && inslot.context.split(".")[0] != context.device) return;
		lastInslot = inslot;
		slot = inslot;
	};
	$: update(inslot);

	export let active: boolean = true;
	export let scale: number = 1;
	export let isTouchPoint: boolean = false;
	let pressed: boolean = false;
	$: activeProfile = context?.profile;
	$: if (activeProfile) {
		pressed = false;
		showEditor = false;
	}

	let state: ActionState | undefined;
	$: {
		if (!slot) {
			state = undefined;
		} else {
			state = slot.states[slot.current_state];
		}
	}

	const off_update_state = listen("update_state", ({ payload }: { payload: { context: string; contents: ActionInstance | null } }) => {
		if (payload.context == slot?.context) slot = payload.contents;
	});

	const off_key_moved = listen("key_moved", ({ payload }: { payload: { context: Context; pressed: boolean } }) => {
		if (JSON.stringify(context) == JSON.stringify(payload.context)) pressed = payload.pressed;
	});

	function select(event: MouseEvent | KeyboardEvent) {
		if (event instanceof MouseEvent && event.ctrlKey) return;
		$openContextMenu = null;
		if (!slot) {
			$inspectedInstance = context;
			return;
		}
		if (slot.action.uuid == "opendeck.multiaction" || slot.action.uuid == "opendeck.toggleaction") {
			$inspectedParentAction = context;
		} else {
			$inspectedInstance = slot.context;
		}
	}

	function onfocus() {
		$openContextMenu = null;
		$inspectedInstance = slot?.context ?? context;
	}

	let contextMenuEl: HTMLDivElement;
	async function contextMenu(event: MouseEvent | KeyboardEvent) {
		event.preventDefault();
		if (!active || !context) return;
		const rect = canvas.getBoundingClientRect();
		let x = event instanceof MouseEvent && event.x ? event.x : rect.left;
		let y = event instanceof MouseEvent && event.y ? event.y : rect.bottom;
		$openContextMenu = { context, x, y };
		await tick();
		contextMenuEl?.querySelector("button")?.focus();
	}

	let showEditor = false;
	export function edit() {
		$openContextMenu = null;
		showEditor = true;
	}

	function copy() {
		$openContextMenu = null;
		if (!context || !slot) return;
		copiedItem.set({ type: "instance", source: context });
	}

	export let handlePaste: ((item: CopiedItem, destination: Context) => Promise<void>) | undefined = undefined;
	async function paste() {
		$openContextMenu = null;
		if (!$copiedItem || !context || !handlePaste) return;
		await handlePaste($copiedItem, context);
	}

	async function clear() {
		$openContextMenu = null;
		if (!slot) return;
		await invoke("remove_instance", { context: slot.context });
		showEditor = false;
		slot = null;
		inslot = slot;
		await tick();
		$inspectedInstance = context;
	}

	let showAlert: boolean = false;
	let showOk: boolean = false;
	let timeouts: number[] = [];
	const off_show_alert = listen("show_alert", ({ payload }: { payload: string }) => {
		if (!slot || payload != slot.context) return;
		timeouts.forEach(clearTimeout);
		showOk = false;
		showAlert = true;
		timeouts = [setTimeout(() => (showAlert = false), 1.5e3)];
	});
	const off_show_ok = listen("show_ok", ({ payload }: { payload: string }) => {
		if (!slot || payload != slot.context) return;
		timeouts.forEach(clearTimeout);
		showAlert = false;
		showOk = true;
		timeouts = [setTimeout(() => (showOk = false), 1.5e3)];
	});

	onDestroy(() => {
		timeouts.forEach(clearTimeout);
		for (const listener of [off_update_state, off_key_moved, off_show_alert, off_show_ok]) listener.then((off) => off());
	});

	let dropping = false;
	function allowed(transfer: DataTransfer | null) {
		return !slot && !!context && !!transfer?.types.includes("opendeck-" + context.controller.toLowerCase());
	}
	$: selected =
		active &&
		!!context &&
		(typeof $inspectedInstance === "string"
			? slot?.context === $inspectedInstance
			: $inspectedInstance?.device === context.device &&
				$inspectedInstance.profile === context.profile &&
				$inspectedInstance.controller === context.controller &&
				$inspectedInstance.position === context.position);
	let canvas: HTMLCanvasElement;
	let lock = new CanvasLock();
	export let size = 144;
	// Canvas resolution defaults to a square `size`, but rectangular controllers (e.g. the Neo's infobar) can override this.
	export let width: number = size;
	export let height: number = size;
	$: (async () => {
		const sl = structuredClone(slot);
		if (!sl) {
			const unlock = await lock.lock();
			try {
				const ctx = canvas?.getContext("2d");
				if (ctx) ctx.clearRect(0, 0, canvas.width, canvas.height);
				if (active) await invoke("update_image", { context, image: null });
			} finally {
				unlock();
			}
		} else {
			const unlock = await lock.lock();
			try {
				let fallback = sl.action.states[sl.current_state]?.image ?? sl.action.icon;
				if (state && canvas) await renderImage(canvas, context, state, fallback, showOk, showAlert, true, active, pressed, $settings?.rotation);
			} finally {
				unlock();
			}
		}
	})();

	function clearAndRedraw() {
		canvas?.getContext("2d")?.clearRect(0, 0, canvas.width, canvas.height);
		slot = slot;
	}
	$: if ($settings?.rotation != undefined) {
		clearAndRedraw();
	}

	async function triggerVirtualPress() {
		if (!active || !context || !slot) return;
		await invoke("trigger_virtual_press", { context });
	}

	$: accessibleLabel =
		label +
		(slot ? ": " + $actionLabel(slot.action) + (state?.show && (state?.text_override || state?.text) ? " - " + (state.text_override || state.text) : "") : "");
</script>

<div class="well" class:dial={context?.controller === "Encoder"} class:bar={context?.controller === "Infobar"} class:touch={isTouchPoint} style:--scale={scale}>
	<canvas
		bind:this={canvas}
		class:occupied={!!slot}
		class:dropping
		class:selected
		aria-selected={active ? selected : undefined}
		on:dragenter={(e) => (dropping = allowed(e.dataTransfer))}
		on:dragleave={() => (dropping = false)}
		on:drop={() => (dropping = false)}
		{width}
		{height}
		draggable={active && slot != null}
		{tabindex}
		{role}
		aria-label={accessibleLabel}
		on:dragstart
		on:dragover|preventDefault={(event) => {
			if (event.dataTransfer)
				event.dataTransfer.dropEffect = !allowed(event.dataTransfer) ? "none" : event.dataTransfer.types.includes("action") ? "copy" : "move";
		}}
		on:drop
		on:click|stopPropagation={select}
		on:dblclick|stopPropagation={triggerVirtualPress}
		on:keydown={(e) => {
			if (!active || !context) return;
			if (e.key == "Enter") select(e);
			else if (slot && e.key == "F2") edit();
			else if ((e.ctrlKey || e.metaKey) && e.key == "c") copy();
			else if ((e.ctrlKey || e.metaKey) && e.key == "v") paste();
			else if (e.key == "Delete") clear();
			else if (e.key == "ContextMenu" || (e.shiftKey && e.key == "F10")) contextMenu(e);
		}}
		on:keyup|stopPropagation={(e) => {
			if (!active || !context) return;
			if (e.key == " ") select(e);
		}}
		on:focus={onfocus}
		on:contextmenu={contextMenu}
	/>
	{#if context?.controller === "Encoder" && slot}
		<div aria-hidden="true" class="display">
			<span>{$actionLabel(slot.action)}</span>
			{#if state?.show && (state.text_override || state.text)}<strong>{state.text_override || state.text}</strong>{/if}
		</div>
	{/if}
	{#if isTouchPoint && !slot}
		<div class="touch-line"></div>
	{/if}
</div>

{#if $openContextMenu && $openContextMenu?.context == context}
	<div bind:this={contextMenuEl} class="menu" style={`left:min(${$openContextMenu.x}px,100vw - 188px); top:min(${$openContextMenu.y}px,100vh - 148px);`}>
		{#if !slot}
			<button
				class="flex flex-row items-center w-full p-2 hover:bg-neutral-600 transition-colors rounded-lg cursor-pointer"
				disabled={!$copiedItem}
				on:click|stopPropagation={paste}
			>
				<Clipboard size="18" class="text-neutral-300" />
				<span class="ml-2">{$t("key.paste")}</span>
			</button>
		{:else}
			<button class="flex flex-row items-center w-full p-2 hover:bg-neutral-600 transition-colors rounded-t-lg cursor-pointer" on:click|stopPropagation={edit}>
				<Pencil size="18" class="text-neutral-300" />
				<span class="ml-2">{$t("key.edit")}</span>
			</button>
			<button class="flex flex-row items-center w-full p-2 hover:bg-neutral-600 transition-colors cursor-pointer" on:click|stopPropagation={copy}>
				<Copy size="18" class="text-neutral-300" />
				<span class="ml-2">{$t("key.copy")}</span>
			</button>
			<button class="flex flex-row items-center w-full p-2 hover:bg-neutral-600 transition-colors rounded-b-lg cursor-pointer" on:click|stopPropagation={clear}>
				<Trash size="18" class="text-red-400" />
				<span class="ml-2">{$t("key.delete")}</span>
			</button>
		{/if}
	</div>
{/if}

{#if slot && showEditor}
	<InstanceEditor bind:instance={slot} bind:showEditor />
{/if}

<style>
	.well {
		position: relative;
		display: grid;
		place-items: center;
		flex: none;
		width: var(--stride, 72px);
		height: var(--pitch, 72px);
	}
	canvas {
		width: calc(var(--face, 60px) * var(--scale));
		height: calc(var(--face, 60px) * var(--scale));
		border-radius: 19%;
		background: var(--well);
		box-shadow: 0 0 0 3px #494949;
		transition:
			box-shadow var(--feedback),
			background-color var(--feedback);
		cursor: pointer;
	}
	canvas[role="presentation"] {
		pointer-events: none;
		box-shadow: none;
	}
	canvas.occupied {
		background: black;
		cursor: grab;
	}
	canvas:hover {
		box-shadow: 0 0 0 3px #777;
	}
	canvas.selected,
	canvas.dropping {
		box-shadow: 0 0 0 3px var(--focus);
	}
	canvas:focus-visible {
		outline: 2px solid var(--signal);
		outline-offset: 5px;
	}
	.dial {
		height: calc(var(--pitch) * 1.82);
		padding-top: calc(var(--pitch) * 0.82);
	}
	.dial canvas,
	.touch canvas {
		border-radius: 50%;
	}
	.display {
		position: absolute;
		top: calc(var(--pitch) * 0.06);
		width: calc(var(--pitch) * 0.96);
		height: calc(var(--pitch) * 0.63);
		display: flex;
		flex-direction: column;
		justify-content: center;
		font-size: clamp(10px, var(--pitch) * 0.115, 13px);
		line-height: 1.4;
		text-align: center;
		pointer-events: none;
	}
	.display > * {
		overflow: hidden;
		white-space: nowrap;
		text-overflow: ellipsis;
	}
	.display span {
		display: -webkit-box;
		-webkit-line-clamp: 2;
		line-clamp: 2;
		-webkit-box-orient: vertical;
		overflow-wrap: anywhere;
		white-space: normal;
	}
	.display strong {
		font-size: 1.2em;
	}
	.bar {
		width: calc(2 * var(--pitch));
	}
	.bar canvas {
		width: 90%;
		height: 42%;
		border-radius: 6px;
	}
	.touch canvas {
		height: 48%;
		width: 48%;
	}
	.touch-line {
		position: absolute;
		width: 22%;
		height: 3px;
		background: var(--muted);
		pointer-events: none;
	}
	.menu {
		position: fixed;
		z-index: 10;
		width: 180px;
		background: var(--raised);
		border: 1px solid var(--edge);
		box-shadow: 0 8px 24px #0006;
		border-radius: 12px;
		padding: 4px;
	}
	.menu button {
		border-radius: 8px;
	}
</style>
