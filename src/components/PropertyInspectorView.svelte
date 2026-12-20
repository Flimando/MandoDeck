<script lang="ts">
	import X from "phosphor-svelte/lib/X";

	import type { ActionInstance } from "$lib/ActionInstance";
	import type { DeviceInfo } from "$lib/DeviceInfo";
	import type { Profile } from "$lib/Profile";

	import { localisations } from "$lib/settings";
	import { t } from "$lib/i18n";
	import { getWebserverUrl, getWebSocketPort } from "$lib/ports";
	import { inspectedInstance, inspectedParentAction } from "$lib/propertyInspector";

	import { invoke } from "@tauri-apps/api/core";
	import { listen } from "@tauri-apps/api/event";

	let iframes: { [context: string]: HTMLIFrameElement } = {};
	let iframeContainer: HTMLDivElement;
	let iframeClosePopup: HTMLButtonElement;
	let iframePopupsOpen: string[] = [];

	export let device: DeviceInfo;
	export let profile: Profile;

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

	window.addEventListener("message", ({ data }) => {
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
	});

	const nonNull = <T,>(o: T | null): o is T => o != null;
	$: instances = profile.keys
		.filter(nonNull)
		.reduce((prev, current) => prev.concat(current.children ? [current, ...current.children] : current), [] as ActionInstance[])
		.concat(profile.sliders.filter(nonNull))
		.concat(profile.infobars.filter(nonNull));

	listen("plugin_reloaded", ({ payload }: { payload: string }) => {
		for (const instance of instances) {
			if (instance.action.plugin == payload && iframes[instance.context]) {
				iframes[instance.context].src += "";
				if ($inspectedInstance == instance.context) {
					invoke("switch_property_inspector", { new: instance.context });
				}
			}
		}
	});
	$: current = instances.find((i) => i.context === $inspectedInstance);
	function selectedPosition(selection: typeof $inspectedInstance, deviceId: string, instance?: ActionInstance) {
		if (typeof selection === "string") {
			if (!instance) return;
			const [, , controller, index] = selection.split(".");
			return { controller, position: Number(index) };
		}
		if (selection?.device === deviceId) return selection;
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
	$: location = controlLabel($inspectedParentAction ?? selectedPosition($inspectedInstance, device.id, current), device, $t);
	const modifier = navigator.userAgent.toLowerCase().includes("mac") ? "⌘" : "Ctrl";
</script>

<svelte:window
	on:keydown={(event) => {
		if (event.key == "Escape" && iframePopupsOpen.length > 0) {
			closePopup(iframePopupsOpen[iframePopupsOpen.length - 1]);
		}
	}}
/>

<div class="inspector-header">
	<strong>{location || $t("property_inspector.title")}</strong>
	{#if current}<span>{$localisations?.[current.action.plugin]?.[current.action.uuid]?.Name ?? current.action.name}</span>{/if}
	{#if !current?.action.property_inspector && !$inspectedParentAction}<span class="hint">{$t(!location ? "ui.select" : current ? "ui.none" : "ui.drop")}</span
		>{/if}
</div>
<div class="inspector" bind:this={iframeContainer}>
	<button
		bind:this={iframeClosePopup}
		on:click={() => closePopup(iframePopupsOpen[iframePopupsOpen.length - 1])}
		aria-label={$t("settings.close")}
		class="absolute top-2 right-2 text-neutral-300 hidden"
	>
		<X size={18} />
	</button>
	{#if !current?.action.property_inspector && !iframePopupsOpen.length}
		<div class="empty">
			{#if $inspectedParentAction}<span>{$t("parent_action_view.drag_copy")}</span>{:else if current || !location}
				<span><kbd>F2</kbd>{$t("key.edit")}</span>
				<span><kbd>{modifier} + C</kbd>{$t("key.copy")}</span>
				<span><kbd>Del</kbd>{$t("key.delete")}</span>
			{:else}
				<span><kbd>{modifier} + V</kbd>{$t("key.paste")}</span>
			{/if}
		</div>
	{/if}
	{#each instances as instance (instance.context)}
		{#if instance.action.property_inspector}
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
	.inspector-header {
		display: flex;
		align-items: center;
		gap: 16px;
		padding: 12px 20px;
		min-height: 44px;
		background: var(--panel);
		border-top: 1px solid var(--line);
		white-space: nowrap;
		overflow: hidden;
	}
	.inspector-header span {
		overflow: hidden;
		text-overflow: ellipsis;
	}
	strong {
		color: var(--signal);
		font-weight: 500;
		flex: none;
	}
	.hint {
		color: var(--secondary);
		font-size: 13px;
		margin-left: auto;
	}
	.inspector {
		background: var(--panel);
		height: clamp(200px, 33vh, 384px);
		overflow: auto;
		top: 0;
		left: 0;
	}
	.empty {
		height: 100%;
		display: flex;
		align-items: center;
		justify-content: center;
		flex-wrap: wrap;
		gap: 16px;
		color: var(--secondary);
		font-size: 13px;
		padding: 16px;
	}
	.empty span {
		display: flex;
		align-items: center;
		gap: 8px;
	}
	kbd {
		background: var(--raised);
		border: 1px solid var(--edge);
		border-bottom-width: 2px;
		border-radius: 5px;
		color: var(--ink);
		font:
			500 12px/20px "Deck UI",
			sans-serif;
		padding: 0 6px;
	}
</style>
