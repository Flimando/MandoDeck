<script lang="ts">
	import type { Action } from "$lib/Action";
	import type { ActionInstance } from "$lib/ActionInstance";
	import type { Context } from "$lib/Context";
	import type { DeviceInfo } from "$lib/DeviceInfo";
	import type { Profile } from "$lib/Profile";
	import type { CopiedItem } from "$lib/propertyInspector";

	import Key from "./Key.svelte";

	import { t } from "$lib/i18n";
	import { inspectedInstance, inspectedParentAction } from "$lib/propertyInspector";

	import { invoke } from "@tauri-apps/api/core";
	import { listen } from "@tauri-apps/api/event";

	export let device: DeviceInfo;
	export let profile: Profile;

	export let selectedDevice: string;
	let cells: Record<string, Key> = {};
	export function edit(controller: string, position: number) {
		cells[controller + position]?.edit();
	}

	type UpdateStateEvent = { context: string; contents: ActionInstance | null };
	type InstanceRequest = () => Promise<ActionInstance | null>;

	// Creating or moving an instance sends willAppear to its plugin before the backend replies.
	// If the plugin sets its image or title straight away, that update_state event can arrive first,
	// and the reply still holds the instance as it was before the change. Prefer the newest update_state.
	async function withLatestState(destination: Context, request: InstanceRequest): Promise<ActionInstance | null> {
		const target = `${destination.device}.${destination.profile}.${destination.controller}.${destination.position}.0`;
		let latest: ActionInstance | null = null;

		const unlisten = await listen<UpdateStateEvent>("update_state", ({ payload }) => {
			if (payload.context == target) latest = payload.contents;
		});

		try {
			const response = await request();
			return response && latest ? latest : response;
		} finally {
			unlisten();
		}
	}

	function handleDragStart({ dataTransfer }: DragEvent, controller: string, position: number) {
		if (!dataTransfer) return;
		dataTransfer.effectAllowed = "move";
		dataTransfer.setData("opendeck-" + controller.toLowerCase(), "1");
		dataTransfer.setData("controller", controller);
		dataTransfer.setData("position", position.toString());
	}

	function slots(controller: string) {
		return controller === "Encoder" ? profile.sliders : controller === "Infobar" ? profile.infobars : profile.keys;
	}

	let assigning = false;
	export async function assign(action: Action, context: Context) {
		if (assigning || context.device !== device.id || context.profile !== profile.id || !action.controllers.includes(context.controller)) return;
		const array = slots(context.controller);
		if (array[context.position]) return;
		assigning = true;
		try {
			const instance = await withLatestState(context, () => invoke<ActionInstance | null>("create_instance", { context, action }));
			if (!instance || context.profile !== profile.id) return;
			array[context.position] = instance;
			profile = profile;
			if (selectedDevice === device.id) $inspectedInstance = instance.context;
		} finally {
			assigning = false;
		}
	}

	async function move(source: Context, destination: Context, retain: boolean) {
		if (source.controller !== destination.controller || slots(destination.controller)[destination.position]) return;
		const instance = await withLatestState(destination, () => invoke<ActionInstance | null>("move_instance", { source, destination, retain }));
		if (!instance || destination.profile !== profile.id) return;
		const array = slots(destination.controller);
		array[destination.position] = instance;
		if (!retain) array[source.position] = null;
		profile = profile;
		if (selectedDevice === device.id) $inspectedInstance = instance.context;
	}

	async function handleDrop({ dataTransfer }: DragEvent, controller: string, position: number) {
		const destination = { device: device.id, profile: profile.id, controller, position };
		if (dataTransfer?.getData("action")) {
			await assign(JSON.parse(dataTransfer.getData("action")), destination);
		} else if (dataTransfer?.getData("controller")) {
			const source = { ...destination, controller: dataTransfer.getData("controller"), position: Number(dataTransfer.getData("position")) };
			await move(source, destination, false);
		}
	}

	async function handlePaste(item: CopiedItem, destination: Context) {
		if (item.type === "action") await assign(item.action, destination);
		else await move(item.source, destination, true);
	}

	// Grid navigation: track focused cell and compute row lengths for arrow key movement.
	let focusedRow = 0;
	let focusedCol = 0;

	$: gridRowLengths = [
		...Array(device.rows).fill(device.columns),
		...(device.encoders > 0 ? [device.encoders] : []),
		...(device.touchpoints > 0 || device.infobars > 0 ? [device.touchpoints + device.infobars] : []),
	];
	$: encoderRowIndex = device.rows;
	$: touchpointRowIndex = device.rows + (device.encoders > 0 ? 1 : 0);
	$: columns = Math.max(1, device.columns, device.encoders, device.touchpoints + device.infobars * 2);
	$: rows = Math.max(1, gridRowLengths.length);
	let stageWidth = 0,
		stageHeight = 0;
	function measureStage(node: HTMLElement) {
		const observer = new ResizeObserver(() => {
			stageWidth = node.clientWidth;
			stageHeight = node.clientHeight;
		});
		observer.observe(node);
		return { destroy: () => observer.disconnect() };
	}
	// Plus models have wider horizontal spacing and a display above the encoders.
	$: spacing = device.encoders ? 1.32 : 1;
	$: pitch = Math.max(
		48,
		Math.floor(
			Math.min(
				136,
				columns === 5 ? stageWidth * 0.135 : 136,
				(stageWidth - 48) / (columns * spacing),
				(stageHeight - 20) / (rows + (device.encoders ? 0.82 : 0)),
			),
		),
	);
	$: face = Math.round(pitch * 0.8);
	$: stride = Math.round(pitch * spacing);

	function flatIndexFromRowCol(row: number, col: number): number {
		let index = 0;
		for (let r = 0; r < row; r++) index += gridRowLengths[r];
		return index + col;
	}

	function rowColFromFlatIndex(flatIndex: number): [number, number] {
		let remaining = flatIndex;
		for (let r = 0; r < gridRowLengths.length; r++) {
			if (remaining < gridRowLengths[r]) return [r, remaining];
			remaining -= gridRowLengths[r];
		}
		return [0, 0];
	}

	function handleGridKeydown(event: KeyboardEvent) {
		const target = event.target as HTMLElement;
		if (target.getAttribute("role") !== "gridcell") return;
		if (!["ArrowUp", "ArrowDown", "ArrowLeft", "ArrowRight", "Home", "End"].includes(event.key)) return;

		event.preventDefault();
		event.stopPropagation();

		let newRow = focusedRow;
		let newCol = focusedCol;

		switch (event.key) {
			case "ArrowRight":
				newCol = Math.min(focusedCol + 1, gridRowLengths[focusedRow] - 1);
				break;
			case "ArrowLeft":
				newCol = Math.max(focusedCol - 1, 0);
				break;
			case "ArrowDown":
				newRow = Math.min(focusedRow + 1, gridRowLengths.length - 1);
				newCol = Math.min(focusedCol, gridRowLengths[newRow] - 1);
				break;
			case "ArrowUp":
				newRow = Math.max(focusedRow - 1, 0);
				newCol = Math.min(focusedCol, gridRowLengths[newRow] - 1);
				break;
			case "Home":
				newCol = 0;
				break;
			case "End":
				newCol = gridRowLengths[focusedRow] - 1;
				break;
		}

		if (newRow === focusedRow && newCol === focusedCol) return;

		focusedRow = newRow;
		focusedCol = newCol;

		const grid = event.currentTarget as HTMLElement;
		const cells = grid.querySelectorAll("[role='gridcell']");
		(cells[flatIndexFromRowCol(newRow, newCol)] as HTMLElement)?.focus();
	}

	function clearSelection(event: MouseEvent) {
		if (!(event.target as Element).closest("dialog")) inspectedInstance.set(null);
	}
	function handleGridFocusin(event: FocusEvent) {
		const grid = event.currentTarget as HTMLElement;
		const cells = Array.from(grid.querySelectorAll("[role='gridcell']"));
		const index = cells.indexOf(event.target as Element);
		if (index === -1) return;
		[focusedRow, focusedCol] = rowColFromFlatIndex(index);
	}
</script>

{#key device}
	<span id={"grid-description-" + device.id} class="sr-only">{$t("device_view.grid_description")}</span>
	<div
		class="stage flex overflow-auto min-h-0"
		use:measureStage
		class:hidden={$inspectedParentAction || selectedDevice != device.id}
		role="grid"
		aria-label={device.name}
		aria-describedby={"grid-description-" + device.id}
		tabindex="-1"
		on:click={clearSelection}
		on:keyup|self={() => inspectedInstance.set(null)}
		on:keydown|capture={handleGridKeydown}
		on:focusin={handleGridFocusin}
	>
		<div class="deck" style:--pitch={pitch + "px"} style:--face={face + "px"} style:--stride={stride + "px"} style:min-width={columns * stride + "px"}>
			<div class="flex flex-col" role="rowgroup">
				{#each { length: device.rows } as _, r}
					<div class="flex flex-row" role="row">
						{#each { length: device.columns } as _, c}
							<Key
								bind:this={cells["Keypad" + (r * device.columns + c)]}
								context={{ device: device.id, profile: profile.id, controller: "Keypad", position: r * device.columns + c }}
								bind:inslot={profile.keys[r * device.columns + c]}
								on:drop={(event) => handleDrop(event, "Keypad", r * device.columns + c)}
								on:dragstart={(event) => handleDragStart(event, "Keypad", r * device.columns + c)}
								{handlePaste}
								size={device.id.startsWith("sd-") && device.rows == 4 && device.columns == 8 ? 192 : 144}
								label="{$t('device_view.key')} {String.fromCharCode(65 + r)}{c + 1}"
								tabindex={focusedRow === r && focusedCol === c ? 0 : -1}
							/>
						{/each}
					</div>
				{/each}
			</div>

			<div class="encoders" role="row" style:--count={device.encoders}>
				{#each { length: device.encoders } as _, i}
					<Key
						bind:this={cells["Encoder" + i]}
						context={{ device: device.id, profile: profile.id, controller: "Encoder", position: i }}
						bind:inslot={profile.sliders[i]}
						on:drop={(event) => handleDrop(event, "Encoder", i)}
						on:dragstart={(event) => handleDragStart(event, "Encoder", i)}
						{handlePaste}
						size={device.id.startsWith("sd-") && device.rows == 4 && device.columns == 8 ? 192 : 144}
						label="{$t('device_view.encoder')} {i + 1}"
						tabindex={focusedRow === encoderRowIndex && focusedCol === i ? 0 : -1}
					/>
				{/each}
			</div>

			<div class="flex flex-row items-center" role="row">
				{#each { length: device.touchpoints } as _, i}
					<!-- On the Stream Deck Neo, the infobar display sits physically between the two touchpoints. -->
					{#if device.infobars > 0 && i === 1}
						{#each { length: device.infobars } as _, j}
							<div class="flex items-center">
								<Key
									bind:this={cells["Infobar" + j]}
									context={{ device: device.id, profile: profile.id, controller: "Infobar", position: j }}
									bind:inslot={profile.infobars[j]}
									on:drop={(event) => handleDrop(event, "Infobar", j)}
									on:dragstart={(event) => handleDragStart(event, "Infobar", j)}
									{handlePaste}
									size={device.id.startsWith("sd-") && device.rows == 4 && device.columns == 8 ? 192 : 144}
									width={248}
									height={58}
									label={"Infobar " + (j + 1)}
									tabindex={focusedRow === touchpointRowIndex && focusedCol === j + 1 ? 0 : -1}
								/>
							</div>
						{/each}
					{/if}
					<Key
						bind:this={cells["Keypad" + (device.rows * device.columns + i)]}
						context={{ device: device.id, profile: profile.id, controller: "Keypad", position: device.rows * device.columns + i }}
						bind:inslot={profile.keys[device.rows * device.columns + i]}
						on:drop={(event) => handleDrop(event, "Keypad", device.rows * device.columns + i)}
						on:dragstart={(event) => handleDragStart(event, "Keypad", device.rows * device.columns + i)}
						{handlePaste}
						size={device.id.startsWith("sd-") && device.rows == 4 && device.columns == 8 ? 192 : 144}
						isTouchPoint
						label="{$t('device_view.touchpoint')} {i + 1}"
						tabindex={focusedRow === touchpointRowIndex && focusedCol === (i === 0 ? 0 : i + device.infobars) ? 0 : -1}
					/>
				{/each}
			</div>
		</div>
	</div>
{/key}

<style>
	.stage {
		flex: 1 1 0;
		padding: 8px 16px;
	}
	.deck {
		margin: auto;
	}
	[role="row"] {
		display: flex;
		justify-content: space-around;
	}
	.encoders {
		position: relative;
	}
	.encoders:not(:empty)::before {
		content: "";
		position: absolute;
		inset: calc(var(--pitch) * 0.06) calc((100% / var(--count) - var(--face)) / 2) auto;
		height: calc(var(--pitch) * 0.63);
		border-radius: 7px;
		background: black;
		box-shadow: 0 0 0 2px var(--edge);
	}
</style>
