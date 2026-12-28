<script lang="ts">
	import Plus from "phosphor-svelte/lib/Plus";

	import X from "phosphor-svelte/lib/X";

	import { acceptsChild, childIndex, keyLogic, patternId, patternLabel, patterns, type LogicChange, type LogicSettings } from "$lib/keyLogic";
	import { profileOperations } from "$lib/profileOperations";
	import type { Action } from "$lib/Action";
	import type { ActionInstance } from "$lib/ActionInstance";
	import type { Profile } from "$lib/Profile";

	import Trash from "phosphor-svelte/lib/Trash";
	import Key from "./Key.svelte";

	import { t } from "$lib/i18n";
	import { actionLabel } from "$lib/actionLabel";
	import { copiedItem, inspectedInstance, inspectedParentAction } from "$lib/propertyInspector";

	import { invoke } from "@tauri-apps/api/core";
	import { onMount, tick } from "svelte";

	export let profile: Profile;
	export let parent: ActionInstance;

	let dropping = false;
	let listEl: HTMLDivElement;
	onMount(() => {
		const first = (listEl?.querySelector(".chosen") ?? listEl?.querySelector("[role='listitem']")) as HTMLElement | null;
		first?.focus();
	});

	$: children = parent.children!;
	$: parentUuid = parent.action.uuid;
	$: parentContext = parent.context;
	$: logic = parentUuid === keyLogic ? (parent.settings as LogicSettings) : null;
	$: title = logic ? $t("logic.title") : parentUuid === "opendeck.toggleaction" ? $t("parent_action_view.toggle") : $t("parent_action_view.multi");
	$: full = logic && children.length >= patterns.length;
	let saveFailed = false;

	async function configure(change: LogicChange, control: HTMLInputElement | HTMLSelectElement) {
		const context = parentContext;
		const target = $inspectedParentAction!;
		saveFailed = false;
		try {
			const settings = await profileOperations.run(target.device, () => invoke<LogicSettings>("set_key_logic", { context, change }));
			if (profile.keys[target.position]?.context === context) profile.keys[target.position]!.settings = settings;
		} catch {
			saveFailed = true;
			if (!logic || !control.isConnected) return;
			control.value = String("assign" in change ? patternId(logic.patterns[change.assign.index]) : "gapMs" in change ? logic.gapMs : logic.holdMs);
		}
	}

	function setTime(field: "gapMs" | "holdMs", input: HTMLInputElement) {
		const ms = Math.round(input.valueAsNumber);
		if (!Number.isFinite(ms) || ms < Number(input.min) || ms > Number(input.max)) {
			input.value = String(logic![field]);
			return;
		}
		input.value = String(ms);
		configure(field === "gapMs" ? { gapMs: ms } : { holdMs: ms }, input);
	}

	function handleDragOver(event: DragEvent) {
		event.preventDefault();
		if (event.dataTransfer?.types.includes("action")) event.dataTransfer.dropEffect = "copy";
	}

	export async function addAction(action: Action) {
		const context = $inspectedParentAction;
		if (!context || full || !acceptsChild(parentUuid, action)) return;
		const request = { context, action, parentContext };
		const response = await profileOperations.run(context.device, () => invoke<ActionInstance | null>("create_instance", request));
		if (response && response.context === profile.keys[context.position]?.context) {
			profile.keys[context.position] = response;
			const updated = context.nested ? response.children?.find((item) => item.context === context.nested) : response;
			if ($inspectedParentAction === context) $inspectedInstance = updated?.children?.at(-1)?.context ?? null;
		}
	}

	async function handleDrop({ dataTransfer }: DragEvent) {
		if (dataTransfer?.getData("action")) {
			let action = JSON.parse(dataTransfer?.getData("action"));
			await addAction(action);
		}
	}

	async function handlePaste() {
		if (!$copiedItem || $copiedItem.type != "action") return;
		await addAction($copiedItem.action);
	}

	async function removeInstance(index: number, refocus = false) {
		const target = $inspectedParentAction!;
		const context = children[index].context;
		const updated = await profileOperations.run(target.device, () => invoke<ActionInstance | null>("remove_instance", { context }));
		if (!updated || updated.context !== profile.keys[target.position]?.context) return;
		profile.keys[target.position] = updated;
		if ($inspectedParentAction !== target) return;
		await tick();

		if (!$inspectedInstance || !children.some((item) => item.context === $inspectedInstance)) {
			$inspectedInstance = children[Math.min(index, children.length - 1)]?.context ?? null;
		}
		if (!refocus) return;

		await tick();
		const items = Array.from(listEl?.querySelectorAll("[role='listitem']") ?? []) as HTMLElement[];
		if (items.length == 0) return;

		const targetIndex = children.length == 0 ? 0 : Math.min(index, children.length - 1);
		for (let i = 0; i < items.length; i++) {
			items[i].tabIndex = i == targetIndex ? 0 : -1;
		}
		items[targetIndex]?.focus();
	}

	async function setDelay(index: number, event: Event) {
		const target = event.currentTarget as HTMLInputElement;
		const val = Math.max(0, parseInt(target.value) || 0);
		const request = { parentContext, index, delayMs: val };
		const settings = await profileOperations.run($inspectedParentAction!.device, () => invoke("set_child_delay", request));
		if (parent.context === request.parentContext) {
			parent.settings = settings;
			profile = profile;
		}
	}

	function handleListKeydown(event: KeyboardEvent) {
		if (!["ArrowUp", "ArrowDown", "Home", "End"].includes(event.key)) return;
		const list = event.currentTarget as HTMLElement;
		const items = Array.from(list.querySelectorAll("[role='listitem']"));
		const currentIndex = items.indexOf(document.activeElement?.closest("[role='listitem']") as Element);
		if (currentIndex == -1 || event.target !== items[currentIndex]) return;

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
	function openMulti(context: string) {
		$inspectedParentAction = { ...$inspectedParentAction!, nested: context };
		$inspectedInstance = null;
	}
	function exitParent() {
		$inspectedInstance = parentContext;
		$inspectedParentAction = $inspectedParentAction?.nested ? { ...$inspectedParentAction, nested: undefined } : null;
	}
</script>

<svelte:window
	on:keydown={(event) => {
		if (event.key == "Escape") exitParent();
	}}
/>

<div class="px-6 pt-6 pb-4 text-neutral-300">
	<button class="close-button" on:click={exitParent} aria-label={$t("settings.close")}><X size={18} /></button>
	<div class="flex items-center gap-2">
		{#if $inspectedParentAction?.nested}
			<button class="text-neutral-400 hover:text-neutral-300" on:click={exitParent}>{$t("logic.title")}</button>
			<span class="text-neutral-500" aria-hidden="true">/</span>
		{/if}
		<h1 class="font-semibold text-lg">{title}</h1>
	</div>
	{#if logic}
		<div class="flex flex-wrap gap-x-6 gap-y-2 mt-4 text-sm text-neutral-400">
			<label class="flex items-center gap-2">
				{$t("logic.gap")}
				<input class="w-20" type="number" min="50" max="2000" value={logic.gapMs} on:change={(event) => setTime("gapMs", event.currentTarget)} /> ms
			</label>
			<label class="flex items-center gap-2">
				{$t("logic.duration")}
				<input class="w-20" type="number" min="100" max="10000" value={logic.holdMs} on:change={(event) => setTime("holdMs", event.currentTarget)} /> ms
			</label>
		</div>
		{#if saveFailed}<p class="mt-2 text-red-400" role="alert">{$t("logic.error")}</p>{/if}
	{/if}
</div>

<!-- svelte-ignore a11y-no-noninteractive-element-interactions -->
<div
	bind:this={listEl}
	class="flex flex-col grow min-h-0 overflow-auto"
	on:click={() => ($inspectedInstance = null)}
	role="list"
	aria-label="{title} {$t('parent_action_view.children')}"
	on:keydown={handleListKeydown}
>
	{#each children as instance, index (instance.context)}
		<!-- svelte-ignore a11y-no-noninteractive-tabindex a11y-no-noninteractive-element-interactions -->
		<div
			class="step"
			class:chosen={$inspectedInstance === instance.context}
			class:my-2={parentUuid == "opendeck.toggleaction"}
			on:click|stopPropagation={() => ($inspectedInstance = instance.context)}
			on:focus|stopPropagation={() => ($inspectedInstance = instance.context)}
			on:keydown={(e) => {
				if (e.target !== e.currentTarget) return;
				if (e.key == "Delete") removeInstance(index, true);
				if (e.key == "Enter" && instance.children) openMulti(instance.context);
			}}
			role="listitem"
			tabindex={index == 0 ? 0 : -1}
		>
			{#if logic}
				{@const id = childIndex(instance.context)}
				{@const selected = logic.patterns[id]}
				<label class="pattern">
					<span class="sr-only">{$t("logic.pattern", { name: $actionLabel(instance.action) })}</span>
					<span class="rhythm" aria-hidden="true">
						{#each Array(selected.presses) as _, i}
							<span class:long={selected.hold && i === selected.presses - 1}></span>
						{/each}
					</span>
					<select
						on:focus={() => ($inspectedInstance = instance.context)}
						value={patternId(selected)}
						on:change={(event) => configure({ assign: { index: id, pattern: patterns[Number(event.currentTarget.value)] } }, event.currentTarget)}
					>
						{#each patterns as choice, n}
							<option value={n} disabled={n !== patternId(selected) && Object.values(logic.patterns).some((p) => patternId(p) === n)}>
								{patternLabel(choice, $t)}
							</option>
						{/each}
					</select>
				</label>
			{:else}
				<span class="step-index">{index + 1}</span>
			{/if}
			<Key
				inslot={instance}
				context={null}
				active={false}
				scale={0.8}
				role="presentation"
				tabindex={-1}
				label={title + " " + $t("parent_action_view.child") + " " + (index + 1)}
			/>
			{#if instance.children}
				<button class="control ml-2" on:click|stopPropagation={() => openMulti(instance.context)}
					>{$t("parent_action_view.multi")} ({instance.children.length})</button
				>
			{:else}
				<p class="ml-2 text-sm text-neutral-300 break-words min-w-0">{$actionLabel(instance.action)}</p>
			{/if}
			<button
				class="icon-button ml-auto mr-2"
				on:click|stopPropagation={() => removeInstance(index)}
				tabindex={-1}
				aria-label={$t("parent_action_view.remove", { name: $actionLabel(instance.action) })}
			>
				<Trash size="18" class="text-neutral-400" />
			</button>
		</div>

		{#if parentUuid == "opendeck.multiaction" && index < children.length - 1}
			<div class="flex flex-row items-center gap-2 ml-14 px-4 py-1 border-l border-neutral-600">
				<span class="text-xs text-neutral-400">{$t("parent_action_view.delay.label")}</span>
				<input
					type="number"
					min="0"
					max="300000"
					step="100"
					value={parent.settings?.delays?.[index] ?? 100}
					on:input={(e) => setDelay(index, e)}
					class="no-spinner w-20 px-1 py-0.5 text-center text-sm text-neutral-300 bg-neutral-900 border border-neutral-600 rounded"
					aria-label={$t("parent_action_view.delay.aria", { name: children[index + 1].action.name })}
				/>
				<span class="text-xs text-neutral-500">ms</span>
			</div>
		{/if}
	{/each}
	{#if full}
		<p class="mx-6 my-4 text-neutral-400" role="status">{$t("logic.full")}</p>
	{:else}
		<!-- svelte-ignore a11y-no-noninteractive-tabindex a11y-no-noninteractive-element-interactions -->
		<div
			class="flex flex-row items-center mx-6 mt-2 mb-4 p-3 bg-neutral-700 hover:bg-neutral-600 transition-colors border border-dashed border-neutral-600 rounded-lg focus-within:outline-solid focus-within:outline-offset-2 focus-within:outline-blue-500"
			on:dragover={handleDragOver}
			class:dropping
			on:dragenter={() => (dropping = true)}
			on:dragleave={() => (dropping = false)}
			on:drop={() => (dropping = false)}
			on:drop={handleDrop}
			on:click={() => ($inspectedInstance = null)}
			on:focus={() => ($inspectedInstance = null)}
			on:keydown={(e) => {
				if ((e.ctrlKey || e.metaKey) && e.key == "v") handlePaste();
			}}
			role="listitem"
			tabindex={children.length == 0 ? 0 : -1}
			aria-label={$t("parent_action_view.drag_copy")}
		>
			<Plus size={18} />
			<p class="ml-2 text-sm text-neutral-400">{$t("parent_action_view.drag_paste")}</p>
		</div>
	{/if}
</div>

<style>
	.pattern {
		display: flex;
		align-items: center;
		gap: 12px;
		margin-inline: 12px;
	}
	.pattern select {
		width: 164px;
	}
	.rhythm {
		display: flex;
		gap: 4px;
		width: 48px;
		color: var(--muted);
	}
	.chosen .rhythm {
		color: var(--signal);
	}
	.rhythm span {
		width: 4px;
		height: 12px;
		background: currentColor;
		border-radius: 2px;
	}
	.rhythm .long {
		width: 16px;
	}
	@media (max-width: 900px) {
		.rhythm {
			display: none;
		}
	}

	.step {
		display: flex;
		align-items: center;
		margin: 3px 24px;
		border-radius: 5px;
		background: var(--sidebar);
		border: 1px solid var(--edge);
		--pitch: 56px;
		--stride: 52px;
		--face: 44px;
		cursor: pointer;
	}
	.step :global(canvas) {
		pointer-events: none;
	}
	.step-index {
		min-width: 44px;
		text-align: center;
		color: var(--muted);
	}
	.step:hover {
		background: var(--raised);
	}
	.step:focus-visible {
		outline: none;
		border-color: var(--signal);
	}
	.step.chosen,
	.dropping {
		border-color: var(--signal);
		background: var(--selected);
	}
	[role="listitem"] {
		flex: none;
	}
	[role="listitem"]:last-child:not(.step) {
		justify-content: center;
		min-height: 64px;
		background-color: transparent;
	}
	:global(.no-spinner::-webkit-outer-spin-button),
	:global(.no-spinner::-webkit-inner-spin-button) {
		-webkit-appearance: none;
		margin: 0;
	}
	:global(.no-spinner[type="number"]) {
		-moz-appearance: textfield;
		appearance: textfield;
	}
</style>
