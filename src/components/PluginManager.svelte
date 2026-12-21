<script lang="ts">
	import X from "phosphor-svelte/lib/X";

	import ArrowClockwise from "phosphor-svelte/lib/ArrowClockwise";
	import ArrowSquareOut from "phosphor-svelte/lib/ArrowSquareOut";
	import CloudArrowDown from "phosphor-svelte/lib/CloudArrowDown";
	import FileArrowUp from "phosphor-svelte/lib/FileArrowUp";
	import Gear from "phosphor-svelte/lib/Gear";
	import MagnifyingGlass from "phosphor-svelte/lib/MagnifyingGlass";
	import Robot from "phosphor-svelte/lib/Robot";
	import Trash from "phosphor-svelte/lib/Trash";
	import WarningCircle from "phosphor-svelte/lib/WarningCircle";
	import ListedPlugin from "./ListedPlugin.svelte";
	import PagedPluginList from "./PagedPluginList.svelte";
	import { sortInstalledPlugins } from "$lib/pluginCatalogue";
	import { onMount } from "svelte";
	import PluginDetails from "./PluginDetails.svelte";
	import Popup from "./Popup.svelte";
	import Tooltip from "./Tooltip.svelte";

	import { t } from "$lib/i18n";
	import { getWebserverUrl } from "$lib/ports";
	import { localisations, settings } from "$lib/settings";
	import { actionList, deviceSelector, PRODUCT_NAME } from "$lib/singletons";

	import { invoke } from "@tauri-apps/api/core";
	import { onOpenUrl } from "@tauri-apps/plugin-deep-link";
	import { ask, message, open } from "@tauri-apps/plugin-dialog";

	// @ts-expect-error
	const fetch = window.fetchNative ?? window.fetch;

	let showPopup: boolean;
	let refreshPending = false;
	let installedSnapshot = "";
	async function refreshInstalled() {
		if (refreshPending) return;
		refreshPending = true;
		try {
			const next = sortInstalledPlugins(await invoke<any[]>("list_plugins"));
			const snapshot = JSON.stringify(next);
			if (snapshot !== installedSnapshot) {
				installedSnapshot = snapshot;
				installed = next;
			}
		} catch (error) {
			console.warn("Could not refresh installed plugins:", error);
		} finally {
			refreshPending = false;
		}
	}
	onMount(() => {
		const timer = setInterval(() => {
			if (showPopup && filter !== "store" && !openDetailsView && !choices) void refreshInstalled();
		}, 3000);
		return () => clearInterval(timer);
	});

	async function installPlugin(name: string, url: string | null, file: string | null, fallback_id: string | null) {
		if (
			!file &&
			!(await ask($t("plugin_manager.install.prompt"), {
				title: $t("plugin_manager.install.title", { name }),
				okLabel: $t("dialog.yes"),
				cancelLabel: $t("dialog.no"),
			}))
		)
			return;
		try {
			await invoke("install_plugin", { url, file, fallback_id });
			message($t("plugin_manager.install.success", { name }), {
				title: $t("plugin_manager.install.success.title", { name }),
				buttons: { ok: $t("dialog.ok") },
			});
			$actionList?.reload();
			await refreshInstalled();
		} catch (error: any) {
			message(error, { title: $t("plugin_manager.install.error", { name }), buttons: { ok: $t("dialog.ok") } });
		}
	}

	let choices: any[] | undefined;
	let choice: number;
	let finishChoice = (_: unknown) => {};
	let cancelChoice = () => {};
	async function chooseAsset(assets: any[]): Promise<any> {
		choice = 0;
		choices = assets;
		try {
			await new Promise((resolve, reject) => {
				finishChoice = resolve;
				cancelChoice = reject;
			});
		} catch (e) {
			throw e;
		} finally {
			choices = undefined;
			finishChoice = (_: unknown) => {};
			cancelChoice = () => {};
		}
		return assets[choice];
	}

	let openDetailsView: string | null = null;
	type GitHubPlugin = {
		name: string;
		author: string;
		repository: string;
		download_url: string | undefined;
		flags?: {
			ai_assisted?: boolean;
		};
	};
	async function installPluginGitHub(id: string, plugin: GitHubPlugin) {
		if (plugin.download_url) {
			await installPlugin(plugin.name, plugin.download_url, null, id);
			return;
		}

		let endpoint = new URL(plugin.repository);
		endpoint.hostname = "api." + endpoint.hostname;
		endpoint.pathname = "/repos" + endpoint.pathname + "/releases";

		let res;
		try {
			res = await (await fetch(endpoint)).json();
		} catch (error: any) {
			message(error, { title: $t("plugin_manager.install.error", { name: plugin.name }), buttons: { ok: $t("dialog.ok") } });
			return;
		}

		if (!Array.isArray(res) || !res.length) return message($t("ui.missing"), { title: $t("plugin_manager.install.error", { name: plugin.name }) });
		let release = res[0];
		if (release.prerelease && res.find((r: any) => !r.prerelease)) release = res.find((r: any) => !r.prerelease);

		let assets = [];
		for (const asset of release.assets) {
			if (asset.name.toLowerCase().endsWith(".streamdeckplugin") || asset.name.toLowerCase().endsWith(".zip")) {
				assets.push(asset);
			}
		}
		if (!assets.length) return message($t("ui.missing"), { title: $t("plugin_manager.install.error", { name: plugin.name }) });
		let selected;
		if (assets.length == 1) selected = assets[0];
		else {
			try {
				selected = await chooseAsset(assets);
			} catch {
				return;
			}
		}

		await installPlugin(plugin.name, selected.browser_download_url, null, id);
	}

	async function installPluginElgato(plugin: any) {
		await installPlugin(plugin.name, `https://plugins.amankhanna.me/rezipped/${plugin.id}.zip`, null, plugin.id);
	}

	async function installPluginFile() {
		const path = await open({ multiple: false, directory: false });
		if (!path) return;
		await installPlugin(path.split(/[\/\\]/).at(-1) ?? path, null, path, null);
	}

	async function removePlugin(plugin: any) {
		if (
			!(await ask($t("plugin_manager.remove.prompt", { name: plugin.name }), {
				title: $t("plugin_manager.remove.title", { name: plugin.name }),
				okLabel: $t("dialog.yes"),
				cancelLabel: $t("dialog.no"),
			}))
		)
			return;
		try {
			await invoke("remove_plugin", { id: plugin.id });
			message($t("plugin_manager.remove.success", { name: plugin.name }), {
				title: $t("plugin_manager.remove.success.title", { name: plugin.name }),
				buttons: { ok: $t("dialog.ok") },
			});
			$actionList?.reload();
			$deviceSelector?.reloadProfiles();
			await refreshInstalled();
		} catch (error: any) {
			message(error, { title: $t("plugin_manager.remove.error", { name: plugin.name }), buttons: { ok: $t("dialog.ok") } });
		}
	}

	async function isUpdateAvailable(plugin: any): Promise<string | false> {
		const id = plugin.id.endsWith(".sdPlugin") ? plugin.id.slice(0, -9) : plugin.id;
		const cataloguePlugin = plugins[id];
		if (!cataloguePlugin || cataloguePlugin.download_url) return false;

		try {
			const endpoint = new URL(cataloguePlugin.repository);
			endpoint.hostname = "api." + endpoint.hostname;
			endpoint.pathname = "/repos" + endpoint.pathname + "/releases/latest";

			const res = await fetch(endpoint);
			if (!res.ok) return false;
			const release = await res.json();

			const normalizeVersion = (v: string) => v.replace(/^v/, "").replace(/^(\d+\.\d+\.\d+)\.\d+$/, "$1");
			if (normalizeVersion(release.tag_name) != normalizeVersion(plugin.version)) {
				return release.tag_name.replace(/^v/, "");
			} else {
				return false;
			}
		} catch (error) {
			console.warn("Failed to check for plugin update:", error);
			return false;
		}
	}

	let installed: any[] = [];


	let plugins: { [id: string]: GitHubPlugin } = {};
	let loading = true;
	let failed = false;
	let archiveFailed = false;
	async function loadCatalogue() {
		loading = true;
		failed = false;
		try {
			const res = await fetch("https://openactionapi.github.io/plugins/catalogue.json");
			if (!res.ok) throw Error(res.statusText);
			const list = await res.json();
			if (!list || typeof list !== "object" || Array.isArray(list)) throw Error();
			plugins = list;
		} catch {
			failed = true;
		} finally {
			loading = false;
		}
	}
	loadCatalogue();

	let showArchive: boolean = false;
	let archivePlugins: any[] | null = null;

	let availableUpdates: { [id: string]: string | false } = {};
	let checkedPlugins = new Set<string>();
	$: if (showPopup && !loading && !failed) {
		for (const plugin of installed) {
			if (!checkedPlugins.has(plugin.id)) {
				checkedPlugins.add(plugin.id);
				isUpdateAvailable(plugin).then((version) => (availableUpdates = { ...availableUpdates, [plugin.id]: version }));
			}
		}
	}

	let pluginVersions: { [id: string]: string } = {};
	$: for (const plugin of installed) {
		if (pluginVersions[plugin.id] != plugin.version) {
			checkedPlugins.delete(plugin.id);
			delete availableUpdates[plugin.id];
			availableUpdates = availableUpdates;
			pluginVersions[plugin.id] = plugin.version;
		}
	}

	let query = "";
	let filter = "all";
	$: if (showPopup && filter !== "store") void refreshInstalled();
	$: term = query.trim().toLowerCase();
	$: matches = installed.filter((p) => [p.name, p.id, p.version, $localisations?.[p.id]?.Name].some((v) => v?.toLowerCase().includes(term)));
	$: catalogue = Object.entries(plugins).filter(([id, p]) => [p.name, id, p.author].some((v) => v?.toLowerCase().includes(term)));
	$: archive = archivePlugins?.filter((p) => [p.name, p.author, p.id].some((v) => v?.toLowerCase().includes(term)));

	onOpenUrl((urls: string[]) => {
		if (!urls[0].includes("installPlugin/")) return;
		let id = urls[0].split("installPlugin/")[1];
		if (!plugins[id]) return;
		installPluginGitHub(id, plugins[id]);
	});
</script>

<button class="icon-button" aria-label={$t("plugin_manager.button")} title={$t("plugin_manager.button")} on:click={() => { showPopup = true; void refreshInstalled(); }}
	><svg width="20" height="20" viewBox="0 0 20 20" fill="none" aria-hidden="true">
		<rect x="1.5" y="1.5" width="6" height="6" rx="1.5" stroke="#61caff" stroke-width="2" />
		<path d="M12 2h6v6h-6z" fill="#63da9e" transform="rotate(45 15 5)" />
		<path d="M1 15h7m-3.5-3.5v7" stroke="#e891ff" stroke-width="2.3" stroke-linecap="round" />
		<circle cx="15" cy="15" r="4" fill="#ffbf52" />
	</svg></button
>
<svelte:window
	on:keydown={(event) => {
		if (event.key == "Escape") {
			if (showPopup || choices || openDetailsView) event.preventDefault();
			if (choices) cancelChoice();
			else if (openDetailsView) openDetailsView = null;
			else showPopup = false;
		}
	}}
/>

<Popup width={980} show={showPopup} label={$t("plugin_manager.title")}>
	<svelte:fragment slot="header">
		<button class="close-button" on:click={() => (showPopup = false)} aria-label={$t("settings.close")}><X size={18} /></button>
		<h2 class="m-2 font-semibold text-xl text-neutral-300">{$t("plugin_manager.title")}</h2>
		<div class="filters">
			<label class="search"
				><MagnifyingGlass size={18} /><input
					type="search"
					bind:value={query}
					placeholder={$t("plugin_manager.search")}
					aria-label={$t("plugin_manager.search")}
				/></label
			>
			<select bind:value={filter} aria-label={$t("plugin_manager.title")}>
				<option value="all">{$t("plugin_manager.button")}</option>
				<option value="installed">{$t("plugin_manager.installed")}</option>
				<option value="store">{$t("plugin_manager.store")}</option>
			</select>
			<button class="control" on:click={installPluginFile}><FileArrowUp size={18} />{$t("plugin_manager.install_from_file")}</button>
		</div>
	</svelte:fragment>
	<div class="plugins">
		{#if filter !== "store"}
			<h2 class="mx-2 mt-4 mb-2 text-lg text-neutral-400">{$t("plugin_manager.installed")}</h2>
			<div class="plugin-list">
				{#each matches as plugin (plugin.id)}
					<ListedPlugin
						icon={getWebserverUrl(plugin.icon)}
						name={$localisations && $localisations[plugin.id] && $localisations[plugin.id].Name ? $localisations[plugin.id].Name : plugin.name}
						subtitle={plugin.version}
						disconnected={!plugin.registered}
						actionable={!plugin.builtin || !!$settings?.developer}
						action={() => {
							if ($settings?.developer) invoke("reload_plugin", { id: plugin.id });
							else removePlugin(plugin);
						}}
						actionLabel="{$settings?.developer ? $t('plugin_manager.reload') : $t('plugin_manager.remove')}}"
						secondaryAction={!plugin.registered
							? () => invoke("open_log_directory")
							: plugin.has_settings_interface
								? () => invoke("show_settings_interface", { plugin: plugin.id })
								: undefined}
						secondaryActionLabel="{!plugin.registered ? $t('plugin_manager.view_logs') : $t('plugin_manager.plugin_settings')}}"
					>
						<svelte:fragment slot="subtitle">
							{plugin.version}
							{#if availableUpdates[plugin.id]}
								(<span class="text-yellow-400">
									{$t("plugin_manager.available")}
									<button
										class="font-semibold underline"
										on:click={() => (openDetailsView = plugin.id.endsWith(".sdPlugin") ? plugin.id.slice(0, -9) : plugin.id)}
									>
										{availableUpdates[plugin.id]}
									</button></span
								>)
							{/if}
						</svelte:fragment>

						<svelte:fragment slot="secondary">
							{#if !plugin.registered}
								<WarningCircle size="18" class="text-yellow-500" />
							{:else if plugin.has_settings_interface}
								<Gear size="18" class="text-neutral-400" />
							{/if}
						</svelte:fragment>

						{#if $settings?.developer}
							<ArrowClockwise size="18" class="text-neutral-400" />
						{:else if !plugin.builtin}
							<Trash size="18" class="text-neutral-400" />
						{/if}
					</ListedPlugin>
				{/each}
			</div>

			{#if !matches.length}<p class="ml-2 text-neutral-400">{$t(term ? "ui.empty" : "ui.uninstalled")}</p>{/if}
		{/if}
		{#if filter !== "installed"}
			<h2 class="mx-2 mt-4">{$t("plugin_manager.store")}</h2>
			<div class="flex flex-row items-center mx-2 my-4 p-3 space-x-2 bg-yellow-900/20 border-l-2 border-yellow-500 rounded">
				<WarningCircle size="20" class="mt-0.5 text-yellow-500" />
				<div class="text-sm text-yellow-200">
					{$t("plugin_manager.warning", { PRODUCT_NAME })}
				</div>
			</div>

			{#if failed}<p role="alert">{$t("ui.failure")} <button class="control" on:click={loadCatalogue}>{$t("ui.retry")}</button></p>
			{:else if loading}
				<h2 class="mx-2 mt-6 mb-2 text-md text-neutral-400">{$t("plugin_manager.loading.open_source")}</h2>
			{:else}
				<div class="flex flex-row items-center ml-2 mt-6 mb-2 space-x-2">
					<h2 class="font-semibold text-md text-neutral-400">{$t("plugin_manager.open_source")}</h2>
					<Tooltip>{$t("plugin_manager.open_source.tooltip")}</Tooltip>
				</div>
				<PagedPluginList items={catalogue} getKey={(item) => item[0]} let:item>
						{@const [id, plugin] = item}
						<ListedPlugin
							icon="https://openactionapi.github.io/plugins/icons/{id}.png"
							name={plugin.name}
							subtitle={plugin.author}
							action={() => (openDetailsView = id)}
							actionLabel={$t("plugin_manager.view_details")}
						>
							<svelte:fragment slot="subtitle">
								<span>
									{plugin.author}
									{#if plugin.flags?.ai_assisted}
										<Robot size="1em" class="inline align-text-bottom text-yellow-500" />
									{/if}
								</span>
							</svelte:fragment>

							<ArrowSquareOut size="18" class="text-neutral-400" />
						</ListedPlugin>
				</PagedPluginList>
			{/if}

			<div class="flex flex-row items-center mt-6 mb-2">
				<h2 class="mx-2 font-semibold text-md text-neutral-400">{$t("plugin_manager.elgato")}</h2>
				<Tooltip>{$t("plugin_manager.elgato.tooltip")}</Tooltip>
			</div>
			{#if archiveFailed}<p role="alert">{$t("ui.failure")}</p>{/if}{#if !showArchive}
				<button
					class="control ml-2 mt-2"
					on:click={async () => {
						showArchive = true;
						archiveFailed = false;
						try {
							const res = await fetch("https://plugins.amankhanna.me/catalogue.json");
							if (!res.ok) throw Error(res.statusText);
							const list = await res.json();
							if (!Array.isArray(list)) throw Error();
							archivePlugins = list;
						} catch {
							archiveFailed = true;
							showArchive = false;
						}
					}}
				>
					{$t("plugin_manager.elgato.load")}
				</button>
			{:else if !archive}
				<h2 class="mx-2 mt-4 mb-2 text-md text-neutral-400">{$t("plugin_manager.loading.elgato")}</h2>
			{:else}
				<PagedPluginList items={archive} getKey={(plugin) => plugin.id} let:item={plugin}>
						<ListedPlugin
							icon="https://plugins.amankhanna.me/icons/{plugin.id}.png"
							name={plugin.name}
							subtitle={plugin.author}
							action={() => installPluginElgato(plugin)}
							actionLabel={$t("plugin_details.install")}
						>
							<CloudArrowDown size="18" class="text-neutral-400" />
						</ListedPlugin>
				</PagedPluginList>
			{/if}

			{#if "Tacto Connect".toLowerCase().includes(term)}
				<div class="flex flex-row items-center mt-6 mb-2">
					<h2 class="mx-2 font-semibold text-md text-neutral-400">Tacto</h2>
					<Tooltip>{$t("plugin_manager.tacto.tooltip")}</Tooltip>
				</div>
				<div class="plugin-list">
					<ListedPlugin
						icon="https://tacto.live/icon-192.png"
						name="Tacto Connect"
						subtitle="Rivulus"
						action={() => {
							installPluginGitHub("us.rivul.tacto", {
								name: "Tacto Connect",
								author: "Rivulus",
								repository: "https://github.com/RivulusLive/tacto-desktop",
								download_url: undefined,
							});
						}}
						actionLabel={$t("plugin_details.install")}
						secondaryAction={() => window.open("https://tacto.live")}
						secondaryActionLabel={$t("plugin_manager.visit_website")}
					>
						<svelte:fragment slot="secondary">
							<ArrowSquareOut size="18" class="text-neutral-400" />
						</svelte:fragment>

						<CloudArrowDown size="18" class="text-neutral-400" />
					</ListedPlugin>
				</div>
			{/if}
		{/if}
	</div></Popup
>

{#if openDetailsView}
	<PluginDetails
		id={openDetailsView}
		details={plugins[openDetailsView]}
		install={() => {
			// @ts-expect-error
			installPluginGitHub(openDetailsView, plugins[openDetailsView]);
		}}
		close={() => (openDetailsView = null)}
	/>
{/if}

{#if choices}
	<Popup show width={440} label={$t("plugin_manager.choose_asset")}>
		<button class="close-button" on:click={() => cancelChoice()} aria-label={$t("settings.close")}><X size={18} /></button>
		<h3 class="mb-2 font-semibold text-lg text-center">{$t("plugin_manager.choose_asset")}</h3>
		<div class="select-wrapper">
			<select class="w-full bg-neutral-800!" bind:value={choice} aria-label={$t("plugin_manager.choose_asset.label")}>
				{#each choices as choice, i}
					<option value={i}>{choice.name}</option>
				{/each}
			</select>
		</div>
		<button class="primary mt-4 w-full" on:click={finishChoice}>
			{$t("plugin_details.install")}
		</button>
	</Popup>
{/if}

<style>
	.filters {
		display: flex;
		gap: 12px;
		margin-top: 12px;
	}
	.filters label {
		flex: 1;
		min-width: 0;
	}
	.plugins {
		min-height: min(400px, calc(100vh - 212px));
	}
	.plugins h2 {
		font-size: 16px;
		font-weight: 500;
		color: var(--ink);
	}
	.plugin-list {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(min(284px, 100%), 1fr));
		gap: 0 20px;
		margin: 0 8px;
	}
</style>
