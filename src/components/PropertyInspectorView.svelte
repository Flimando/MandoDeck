<script lang="ts">
	import SwitchProfileInspector from "./SwitchProfileInspector.svelte";
	import { isSwitchProfile } from "$lib/switchProfile";
	import ActionIcon from "./ActionIcon.svelte";
	import Pencil from "phosphor-svelte/lib/Pencil";
	import { pageKey, pageNumber, destination } from "$lib/pages";
	import { profileOperations } from "$lib/profileOperations";
	import { onDestroy } from "svelte";
	import X from "phosphor-svelte/lib/X";

	import type { ActionInstance } from "$lib/ActionInstance";
	import type { DeviceInfo } from "$lib/DeviceInfo";
	import type { Profile } from "$lib/Profile";

	import { t } from "$lib/i18n";
	import { actionLabel } from "$lib/actionLabel";
	import { getWebserverUrl, getWebSocketPort } from "$lib/ports";
	import { inspectedInstance, inspectedParentAction } from "$lib/propertyInspector";

	import { invoke } from "@tauri-apps/api/core";
	import { listen } from "@tauri-apps/api/event";
	import { message } from "@tauri-apps/plugin-dialog";

	let iframes: { [context: string]: HTMLIFrameElement } = {};
	let iframeContainer: HTMLDivElement;
	let iframeClosePopup: HTMLButtonElement;
	let iframePopupsOpen: string[] = [];

	export let device: DeviceInfo;
	export let devices: Record<string, DeviceInfo>;
	export let profile: Profile;
	export let pages: string[];
	export let edit: (controller: string, position: number) => void;

	async function iframeOnLoad(event: Event, instance: ActionInstance) {
		const iframe = iframes[instance.context] ?? event.target;
		const split = instance.context.split(".");

		const position = parseInt(split[3]);
		let coordinates: { row: number; column: number };
		if (split[2] == "Encoder") {
			coordinates = { row: 0, column: position };
		} else {
			coordinates = { row: Math.floor(position / device.columns), column: position % device.columns };
		}

		if (instance == null || !iframe?.src || !iframe.src.startsWith(getWebserverUrl())) return;
		const info = JSON.stringify(await invoke("make_info", { plugin: instance.action.plugin }));

		iframe?.contentWindow?.postMessage(
			{
				event: "connect",
				payload: [
					getWebSocketPort(),
					instance.context,
					"registerPropertyInspector",
					info,
					JSON.stringify({
						action: instance.action.uuid,
						context: instance.context,
						device: split[0],
						payload: {
							settings: instance.settings,
							coordinates,
							controller: split[2],
							state: instance.current_state,
							isInMultiAction: parseInt(split[4]) != 0,
						},
					}),
				],
			},
			getWebserverUrl(),
		);
	}

	const closePopup = (context: string) => {
		const iframe = iframes[context];
		if (iframe) {
			iframe.style.position = "";
			iframe.style.left = "";
			iframe.style.top = "";
			iframe.style.width = "100%";
			iframe.style.height = "100%";
			iframe.style.display = $inspectedInstance == context ? "block" : "none";
			iframe.contentWindow?.postMessage({ event: "windowClosed" }, getWebserverUrl());
		}

		iframePopupsOpen = iframePopupsOpen.filter((e) => e != context);

		if (iframePopupsOpen.length == 0) {
			iframeContainer.style.position = "";
			iframeContainer.style.width = "";
			iframeContainer.style.height = "";
			iframeContainer.style.padding = "";
			iframeContainer.style.zIndex = "0";
			iframeContainer.style.maxHeight = "";

			iframeClosePopup.style.display = "none";
		}
	};

	function handleMessage({ data }: MessageEvent) {
		if (data.event == "windowOpened") {
			const iframe = iframes[data.payload];
			iframe.style.position = "absolute";
			iframe.style.left = "36px";
			iframe.style.top = "36px";
			iframe.style.width = "calc(100% - 72px)";
			iframe.style.height = "calc(100% - 72px)";
			iframe.style.display = "block";

			iframePopupsOpen.push(data.payload);

			iframeContainer.style.position = "absolute";
			iframeContainer.style.width = "100%";
			iframeContainer.style.height = "100%";
			iframeContainer.style.padding = "36px";
			iframeContainer.style.zIndex = "20";
			iframeContainer.style.maxHeight = "100vh";

			iframeClosePopup.style.display = "block";
		} else if (data.event == "windowClosed") {
			closePopup(data.payload);
		} else if (data.event == "openUrl") {
			invoke("open_url", { url: data.payload });
		} else if (data.event == "fetch") {
			function combineUint8Arrays(arrays: Uint8Array[]): Uint8Array {
				const totalLength = arrays.reduce((acc, curr) => acc + curr.length, 0);
				let mergedArray = new Uint8Array(totalLength);
				let offset = 0;

				arrays.forEach((item) => {
					mergedArray.set(item, offset);
					offset += item.length;
				});

				return mergedArray;
			}

			window
				// @ts-expect-error
				.fetchCORS(...data.payload.args)
				.then(async (response: Response) => {
					const chunks = [];
					if (response.body) {
						const reader = response.body.getReader();
						while (true) {
							const { done, value } = await reader.read();
							if (done) break;
							chunks.push(value);
						}
					}
					const body = combineUint8Arrays(chunks);

					iframes[data.payload.context]?.contentWindow?.postMessage(
						{
							event: "fetchResponse",
							payload: {
								id: data.payload.id,
								response: {
									url: response.url,
									body,
									headers: response.headers.entries().toArray(),
									status: response.status,
									statusText: response.statusText,
								},
							},
						},
						getWebserverUrl(),
					);
				})
				.catch((error: any) => {
					iframes[data.payload.context]?.contentWindow?.postMessage({ event: "fetchError", payload: { id: data.payload.id, error } }, getWebserverUrl());
				});
		}
	}
	window.addEventListener("message", handleMessage);
	onDestroy(() => window.removeEventListener("message", handleMessage));

	const nonNull = <T,>(o: T | null): o is T => o != null;
	$: instances = profile.keys
		.filter(nonNull)
		.flatMap((item) => [item, ...(item.children ?? []).flatMap((child) => [child, ...(child.children ?? [])])])
		.concat(profile.sliders.filter(nonNull))
		.concat(profile.infobars.filter(nonNull));

	const reloadListener = listen("plugin_reloaded", ({ payload }: { payload: string }) => {
		for (const instance of instances) {
			if (instance.action.plugin == payload && iframes[instance.context]) {
				iframes[instance.context].src += "";
				if ($inspectedInstance == instance.context) {
					invoke("switch_property_inspector", { new: instance.context });
				}
			}
		}
	});
	onDestroy(() => {
		reloadListener.then((off) => off());
	});
	$: if (iframePopupsOpen.length && !instances.some((instance) => iframePopupsOpen.includes(instance.context))) {
		for (const context of iframePopupsOpen) closePopup(context);
	}
	$: current = instances.find((i) => i.context === $inspectedInstance);
	function selectedPosition(selection: typeof $inspectedInstance, deviceId: string, instance?: ActionInstance) {
		if (typeof selection === "string") {
			if (!instance) return;
			const [, , controller, index] = selection.split(".");
			return { controller, position: Number(index) };
		}
		if (selection?.device === deviceId && selection.profile === profile.id) return selection;
	}
	function controlLabel(selection: ReturnType<typeof selectedPosition>, device: DeviceInfo, translate: typeof $t) {
		if (!selection) return "";
		const { position, controller } = selection;
		if (controller === "Encoder") return translate("device_view.encoder") + " " + (position + 1);
		if (controller === "Infobar") return "Infobar " + (position + 1);
		const keyCount = device.rows * device.columns;
		if (position >= keyCount) return translate("device_view.touchpoint") + " " + (position - keyCount + 1);
		const row = String.fromCharCode(65 + Math.floor(position / device.columns));
		return translate("device_view.key") + " " + row + ((position % device.columns) + 1);
	}
	$: position = $inspectedParentAction ?? selectedPosition($inspectedInstance, device.id, current);
	$: location = controlLabel(position, device, $t);
	$: key = current && pageKey(current.action.uuid);

	function updateSwitchSettings(updated: ActionInstance) {
		const item = instances.find((instance) => instance.context === updated.context);
		if (item && isSwitchProfile(item)) {
			item.settings = updated.settings;
			profile = profile;
		}
	}
	$: target = current && key ? destination(pages, profile.id, current) : undefined;
	async function choosePage(instance: ActionInstance, id: string) {
		const index = profile.keys.indexOf(instance);
		if (index < 0 || !pages.includes(id)) return;
		const deviceId = device.id;
		const profileId = profile.id;
		try {
			const updated = await profileOperations.run(deviceId, () =>
				invoke<ActionInstance>("set_page_destination", { context: instance.context, target: id }),
			);
			// An earlier write can replace the object; compare stable context
			// instead of object identity and only update the originating profile.
			if (device.id === deviceId && profile.id === profileId && profile.keys[index]?.context === updated.context &&
				pageKey(profile.keys[index]!.action.uuid) === "jump") {
				profile.keys[index] = updated;
			}
		} catch (error) {
			await message(String(error), { title: $t("pages.title") });
		}
	}
</script>

<svelte:window
	on:keydown={(event) => {
		if (event.key == "Escape" && iframePopupsOpen.length > 0) {
			closePopup(iframePopupsOpen[iframePopupsOpen.length - 1]);
		}
	}}
/>

<div class="inspector" bind:this={iframeContainer}>
	<button
		bind:this={iframeClosePopup}
		on:click={() => closePopup(iframePopupsOpen[iframePopupsOpen.length - 1])}
		aria-label={$t("settings.close")}
		class="absolute top-2 right-2 text-neutral-300 hidden"
	>
		<X size={18} />
	</button>
	{#if current && !iframePopupsOpen.length}
		<div class="inspector-header">
			<ActionIcon action={current.action} />
			<strong>{$actionLabel(current.action)}</strong>
			<span>{location}</span>
			{#if position && !$inspectedParentAction}
				<button
					class="icon-button"
					title={$t("key.edit") + " (F2)"}
					aria-label={$t("key.edit")}
					on:click={() => position && edit(position.controller, position.position)}><Pencil size={18} /></button
				>
			{/if}
		</div>
	{/if}
	{#if key && current && !iframePopupsOpen.length}
		<div class="page-target">
			<label for="page-target">{$t("pages.target")}</label>
			{#if key === "jump"}
				<select id="page-target" value={target ?? ""} on:change={(event) => current && choosePage(current, event.currentTarget.value)}>
					{#if !target}<option disabled value="">{$t("pages.missing")}</option>{/if}
					{#each pages as id}
						<option value={id}>{$t("pages.page", { n: pageNumber(id) })}</option>
					{/each}
				</select>
			{:else}
				<output id="page-target">{target && pages.length > 1 ? $t("pages.page", { n: pageNumber(target) }) : $t("pages.addHint")}</output>
			{/if}
		</div>
	{:else if current && isSwitchProfile(current) && !iframePopupsOpen.length}
		{#key current.context}
			<SwitchProfileInspector instance={current} {device} {devices} onSaved={updateSwitchSettings} />
		{/key}
	{:else if !current?.action.property_inspector && !iframePopupsOpen.length}
		<div class="empty">
			{#if current?.children && position}
				<button
					class="control"
					on:click={() => {
						if (!position || !current) return;
						const nested = profile.keys[position.position]?.context === current.context ? undefined : current.context;
						$inspectedParentAction = { device: device.id, profile: profile.id, controller: position.controller, position: position.position, nested };
					}}>{$t("ui.actions")} ({current.children.length})</button
				>
			{:else if current}{$t("ui.none")}
			{:else if $inspectedParentAction}{$t("parent_action_view.drag_copy")}
			{:else if location}<strong>{location}</strong> {$t("ui.drop")}
			{:else}{$t("ui.select")}{/if}
		</div>
	{/if}
	{#each instances as instance (instance.context)}
		{#if instance.action.property_inspector && !isSwitchProfile(instance)}
			<iframe
				title={$t("property_inspector.title")}
				class="w-full h-full hidden"
				class:block!={$inspectedInstance == instance.context}
				src={getWebserverUrl(instance.action.property_inspector + "|opendeck_property_inspector")}
				name={instance.context}
				bind:this={iframes[instance.context]}
				on:load={(event) => iframeOnLoad(event, instance)}
			/>
		{/if}
	{/each}
</div>

<style>
	.inspector {
		display: flex;
		flex-direction: column;
		flex: none;
		height: clamp(172px, 30vh, 384px);
		background: var(--panel);
		border-top: 2px solid var(--line);
		overflow: auto;
		top: 0;
		left: 0;
	}
	iframe {
		flex: 1;
		min-height: 0;
	}
	.inspector-header {
		display: flex;
		align-items: center;
		gap: 12px;
		padding: 8px 24px;
		min-height: 50px;
	}
	strong {
		font-weight: 600;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}
	.inspector-header span {
		color: var(--muted);
		margin-left: auto;
		flex: none;
	}
	.empty {
		flex: 1;
		display: flex;
		align-items: center;
		justify-content: center;
		gap: 12px;
		color: var(--secondary);
		padding: 16px;
		text-align: center;
	}
	.page-target {
		display: flex;
		align-items: center;
		gap: 16px;
		margin: 8px 24px;
		color: var(--secondary);
	}
	.page-target select {
		min-width: 180px;
	}
</style>
