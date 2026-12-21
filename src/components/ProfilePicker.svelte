<script context="module" lang="ts">
	let nextPickerId = 0;
</script>

<script lang="ts">
	import { tick } from "svelte";
	import CaretDown from "phosphor-svelte/lib/CaretDown";
	import Check from "phosphor-svelte/lib/Check";
	import FolderSimple from "phosphor-svelte/lib/FolderSimple";
	import SquaresFour from "phosphor-svelte/lib/SquaresFour";
	import { moveOption, matchOption } from "$lib/pickerNavigation";

	export let folders: [string, string[]][];
	export let value: string;
	export let label: string;
	export let onPick: (id: string) => void;
	export let placeholder = "";
	export let emptyLabel = "";
	export let disabled = false;
	export let compact = false;
	export let names: Record<string, string> | undefined = undefined;
	export let onOpen: (() => void) | undefined = undefined;

	const id = "profile-picker-" + ++nextPickerId;
	let trigger: HTMLButtonElement;
	let popup: HTMLDivElement;
	let open = false;
	let highlighted: string | undefined;
	$: active = options.indexOf(highlighted ?? "");
	let box = { left: 0, top: 0, width: 0, maxHeight: 0, above: false };
	let query = "";
	let lastTyped = 0;
	$: options = folders.flatMap(([, items]) => items);
	$: selectedGroup = folders.find(([, items]) => items.includes(value))?.[0] ?? "";
	$: selectedName = value ? (names?.[value] ?? value.split("/").pop() ?? value) : placeholder;
	$: if (disabled && open) close();
	$: if (open && folders) void tick().then(position);

	// The panel needs to escape the inspector's scroll container. In a modal,
	// keep it inside that dialog's top layer rather than portalling behind it.
	function portal(node: HTMLElement) {
		const parent = trigger.closest("dialog") ?? document.body;
		parent.appendChild(node);
		return { destroy: () => node.remove() };
	}

	function position() {
		if (!open || !trigger) return;
		const rect = trigger.getBoundingClientRect();
		const margin = 8;
		const gap = 6;
		const below = window.innerHeight - rect.bottom - margin - gap;
		const above = rect.top - margin - gap;
		const natural = popup?.scrollHeight ?? 320;
		const useAbove = below < Math.min(natural, 320) && above > below;
		const maxHeight = Math.max(0, Math.min(336, useAbove ? above : below));
		const width = Math.min(Math.max(rect.width, 226), window.innerWidth - 2 * margin);
		const height = Math.min(natural, maxHeight);
		box = {
			left: Math.max(margin, Math.min(rect.left, window.innerWidth - width - margin)),
			top: useAbove ? rect.top - gap - height : rect.bottom + gap,
			width,
			maxHeight,
			above: useAbove,
		};
	}

	async function show(direction = 1) {
		if (disabled || open) return;
		const selected = options.indexOf(value);
		highlighted = options[selected === -1 ? moveOption(options.length, -1, direction) : selected];
		open = true;
		position();
		onOpen?.();
		await tick();
		position();
		reveal();
	}
	function close(restore = false) {
		open = false;
		query = "";
		if (restore) trigger?.focus();
	}
	function pick(option: string) {
		close(true);
		onPick(option);
	}
	function reveal() {
		if (active >= 0) document.getElementById(id + "-option-" + active)?.scrollIntoView({ block: "nearest", inline: "nearest" });
	}
	function setActive(index: number) {
		highlighted = options[index];
		void tick().then(reveal);
	}

	function keydown(event: KeyboardEvent) {
		if (disabled) return;
		switch (event.key) {
			case "ArrowDown":
			case "ArrowUp": {
				event.preventDefault();
				const direction = event.key === "ArrowDown" ? 1 : -1;
				if (!open) void show(direction);
				else setActive(moveOption(options.length, active, direction));
				break;
			}
			case "Home":
			case "End":
				if (open) {
					event.preventDefault();
					setActive(event.key === "Home" ? 0 : options.length - 1);
				}
				break;
			case "Enter":
			case " ":
				event.preventDefault();
				if (!open) void show();
				else if (options[active] !== undefined) pick(options[active]);
				break;
			case "Escape":
				if (open) {
					event.preventDefault();
					event.stopPropagation();
					close(true);
				}
				break;
			case "Tab":
				close();
				break;
			default:
				if (event.key.length === 1 && !event.ctrlKey && !event.altKey && !event.metaKey) {
					event.preventDefault();
					if (!open) void show();
					const now = Date.now();
					query = now - lastTyped < 650 ? query + event.key : event.key;
					lastTyped = now;
					const labels = options.map((option) => names?.[option] ?? option.split("/").pop() ?? option);
					const match = matchOption(labels, query, query.length === 1 ? active : active - 1);
					if (match >= 0) setActive(match);
				}
		}
	}
	function outside(event: PointerEvent) {
		if (open && event.target instanceof Node && !trigger.contains(event.target) && !popup?.contains(event.target)) close();
	}
</script>

<svelte:window on:pointerdown={outside} on:resize={position} on:scroll|capture={position} on:blur={() => close()} />

<div class="picker" class:compact>
	<button
		bind:this={trigger}
		type="button"
		role="combobox"
		aria-label={selectedName ? label + ": " + (selectedGroup ? selectedGroup + " / " : "") + selectedName : label}
		aria-haspopup="listbox"
		aria-expanded={open}
		aria-controls={open ? id : undefined}
		aria-activedescendant={open && active >= 0 ? id + "-option-" + active : undefined}
		title={value || label}
		{disabled}
		class:expanded={open}
		class:placeholder={!value}
		on:click={() => open ? close() : show()}
		on:keydown={keydown}
		on:blur={() => close()}
	>
		{#if compact}<span class="trigger-icon"><SquaresFour size={17} weight="duotone" /></span>{/if}
		<span class="trigger-text">
			{#if selectedGroup}<span class="trigger-folder">{selectedGroup} /</span>{/if}
			<span class="trigger-name">{selectedName || label}</span>
		</span>
		<span class="caret"><CaretDown size={15} weight="bold" /></span>
	</button>
	{#if open}
		<div
			bind:this={popup}
			use:portal
			class="menu"
			class:above={box.above}
			style:left={box.left + "px"}
			style:top={box.top + "px"}
			style:width={box.width + "px"}
			style:max-height={box.maxHeight + "px"}
			role="listbox"
			aria-label={label}
			{id}
		>
			{#each folders as [folder, items] (folder)}
				{#if items.length}
					<div role="group" aria-label={folder || label} class="group">
						{#if folder}<div class="group-label"><FolderSimple size={15} weight="duotone" />{folder}</div>{/if}
						{#each items as item (item)}
							{@const index = options.indexOf(item)}
							<!-- Focus remains on the combobox; arrow keys and Enter operate aria-activedescendant. -->
							<!-- svelte-ignore a11y-click-events-have-key-events -->
							<div
								id={id + "-option-" + index}
								role="option"
								tabindex="-1"
								aria-selected={item === value}
								class="option"
								class:active={index === active}
								class:selected={item === value}
								class:nested={!!folder}
								title={names?.[item] ?? item}
								on:pointerdown={(event) => event.preventDefault()}
								on:pointermove={() => (highlighted = item)}
								on:click={() => pick(item)}
							>
								<span class="option-icon"><SquaresFour size={16} weight={item === value ? "fill" : "regular"} /></span>
								<span class="option-name">{names?.[item] ?? item.split("/").pop()}</span>
								{#if item === value}<span class="check"><Check size={17} weight="bold" /></span>{/if}
							</div>
						{/each}
					</div>
				{/if}
			{/each}
			{#if !options.length}<div class="empty-menu">{emptyLabel || placeholder || label}</div>{/if}
		</div>
	{/if}
</div>

<style>
	.picker { min-width: 0; width: 100%; }
	button {
		display: flex;
		align-items: center;
		gap: 9px;
		width: 100%;
		min-width: 0;
		min-height: 38px;
		padding: 6px 11px;
		border: 1px solid var(--edge);
		border-radius: 6px;
		background: var(--raised);
		color: var(--ink);
		text-align: left;
		font-size: 13px;
		font-weight: 500;
	}
	.compact { width: auto; max-width: 100%; margin-top: 5px; }
	.compact button { width: auto; max-width: 100%; min-width: min(154px, 100%); background: var(--well); font-size: 14px; }
	button:hover:not(:disabled), button.expanded { background: var(--hover); border-color: var(--signal); }
	button.expanded { box-shadow: inset 0 0 0 1px var(--signal); }
	button.placeholder { color: var(--muted); font-weight: 400; }
	.trigger-icon, .caret, .option-icon, .check { display: grid; place-items: center; flex: none; }
	.trigger-icon, .check { color: var(--signal); }
	.caret { color: var(--secondary); margin-left: auto; transition: transform var(--feedback); }
	.expanded .caret { transform: rotate(180deg); color: var(--signal); }
	.trigger-text { display: flex; align-items: baseline; gap: 5px; min-width: 0; flex: 1; }
	.trigger-folder, .trigger-name, .option-name { white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
	.trigger-folder { color: var(--muted); font-size: 12px; max-width: 44%; flex: 0 1 auto; }
	.trigger-name { min-width: 0; }
	.menu {
		position: fixed;
		z-index: 100;
		box-sizing: border-box;
		padding: 5px;
		overflow-y: auto;
		overscroll-behavior: contain;
		border: 1px solid var(--edge);
		border-radius: 8px;
		background: var(--sidebar);
		box-shadow: 0 12px 30px #0007;
		transform-origin: top;
		animation: reveal 120ms ease-out;
	}
	.menu.above { transform-origin: bottom; }
	.group + .group { border-top: 1px solid var(--edge); margin-top: 4px; padding-top: 4px; }
	.group-label { display: flex; align-items: center; gap: 7px; color: var(--muted); padding: 8px 9px 5px; font-size: 12px; font-weight: 500; overflow-wrap: anywhere; }
	.option {
		display: flex;
		align-items: center;
		gap: 10px;
		min-height: 40px;
		padding: 6px 9px;
		border-radius: 5px;
		cursor: pointer;
		color: var(--ink);
		font-size: 13px;
		font-weight: 500;
	}
	.option-icon { color: var(--muted); width: 19px; }
	.option.nested { padding-left: 18px; }
	.option-name { flex: 1; }
	.option.selected { background: var(--selected); }
	.option.selected .option-icon { color: var(--signal); }
	.option.active { background: var(--hover); box-shadow: inset 2px 0 var(--signal); }
	.option.active.selected { background: var(--selected); box-shadow: inset 2px 0 var(--signal); }
	.empty-menu { color: var(--muted); padding: 12px 10px; font-size: 13px; overflow-wrap: anywhere; }
	@keyframes reveal { from { opacity: 0; transform: scaleY(.97); } to { opacity: 1; transform: scaleY(1); } }
	@media (pointer: coarse) { button, .option { min-height: 44px; } }
	@media (prefers-reduced-motion: reduce) { .menu { animation: none; } .caret { transition: none; } }
</style>
