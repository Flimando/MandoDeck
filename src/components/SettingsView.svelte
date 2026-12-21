<script lang="ts">
	import Stack from "phosphor-svelte/lib/Stack";
	import X from "phosphor-svelte/lib/X";

	import ClockClockwise from "phosphor-svelte/lib/ClockClockwise";
	import ClockCounterClockwise from "phosphor-svelte/lib/ClockCounterClockwise";
	import Gear from "phosphor-svelte/lib/Gear";
	import Heart from "phosphor-svelte/lib/Heart";
	import Scroll from "phosphor-svelte/lib/Scroll";
	import Star from "phosphor-svelte/lib/Star";
	import Popup from "./Popup.svelte";
	import SlidersHorizontal from "phosphor-svelte/lib/SlidersHorizontal";
	import SquaresFour from "phosphor-svelte/lib/SquaresFour";
	import Plugs from "phosphor-svelte/lib/Plugs";
	import HardDrive from "phosphor-svelte/lib/HardDrive";
	import Info from "phosphor-svelte/lib/Info";

	import { t } from "$lib/i18n";
	import { settings } from "$lib/settings";
	import { PRODUCT_NAME } from "$lib/singletons";

	import { invoke } from "@tauri-apps/api/core";
	import { listen } from "@tauri-apps/api/event";
	import { message } from "@tauri-apps/plugin-dialog";

	const sections = [
		{ id: "general", icon: SlidersHorizontal },
		{ id: "devices", icon: SquaresFour },
		{ id: "profiles", icon: Stack },
		{ id: "compatibility", icon: Plugs },
		{ id: "files", icon: HardDrive },
		{ id: "about", icon: Info },
	];
	let section = sections[0];

	let showPopup: boolean;
	let buildInfo: string;
	(async () => (buildInfo = await invoke("get_build_info")))();

	listen("device_brightness", ({ payload }: { payload: { action: string; value: number } }) => {
		if (!$settings) return;
		let value = $settings.brightness;
		switch (payload.action) {
			case "increase":
				value += payload.value;
				break;
			case "decrease":
				value -= payload.value;
				break;
			default:
				value = payload.value;
				break;
		}
		$settings.brightness = Math.max(0, Math.min(100, value));
	});

	async function backupConfig() {
		await message($t("settings.backup_config.prompt"), { title: $t("settings.backup_config.title"), buttons: { ok: $t("dialog.ok") } });
		if (await invoke("backup_config_directory")) {
			await message($t("settings.backup_config.success.prompt"), { title: $t("settings.backup_config.success.title"), buttons: { ok: $t("dialog.ok") } });
		}
	}

	async function restoreConfig() {
		await message($t("settings.restore_config.prompt"), { title: $t("settings.restore_config.title"), buttons: { ok: $t("dialog.ok") } });
		await invoke("restore_config_directory");
	}
</script>

<button class="icon-button" title={$t("settings.button")} aria-label={$t("settings.button")} on:click={() => (showPopup = true)}><Gear size={23} /></button>

<svelte:window
	on:keydown={(event) => {
		if (event.key === "Escape" && !event.defaultPrevented) showPopup = false;
	}}
/>

<Popup show={showPopup} label={$t("settings.button")}>
	<svelte:fragment slot="header">
		<button class="close-button" on:click={() => (showPopup = false)} aria-label={$t("settings.close")}><X size={18} /></button>
		<h2 class="m-2 font-semibold text-xl text-neutral-300">{$t("settings.button")}</h2>
	</svelte:fragment>

	<div class="preferences">
		<nav class="sections" aria-label={$t("settings.button")}>
			{#each sections as item}
				<button aria-current={section === item ? "page" : undefined} on:click={() => (section = item)}
					><svelte:component this={item.icon} size={18} />{$t("ui." + item.id)}</button
				>
			{/each}
		</nav>
		{#key section}
			<section>
				<h3>{$t("ui." + section.id)}{section.id === "about" ? " " + PRODUCT_NAME : ""}</h3>
				{#if section.id === "profiles"}
					<slot />
				{:else if section.id === "general" && $settings}
					<div class="setting">
						<label for="settings-language"
							>{$t("settings.language").replace(/:$/, "")}<small>
								{$t("settings.language.tooltip", { PRODUCT_NAME })}
							</small></label
						>
						<div class="value">
							<div class="select-wrapper">
								<select bind:value={$settings.language} class="w-auto pr-10!" id="settings-language">
									<option value="de">Deutsch</option>
									<option value="en">English</option>
									<option value="es">Español</option>
									<option value="fr">Français</option>
									<option value="pt_BR">Português (Brasil)</option>
									<option value="sv">Svenska</option>
									<option value="uk">Українська</option>
									<option value="zh_CN">中文</option>
									<option value="ja">日本語</option>
									<option value="ko">한국어</option>
								</select>
							</div>
						</div>
					</div>
					<div class="setting">
						<label for="settings-autolaunch"
							>{$t("settings.autolaunch").replace(/:$/, "")}<small>
								{$t("settings.autolaunch.tooltip.1", { PRODUCT_NAME })}
								{#if buildInfo?.split("</summary>")[0]?.includes("linux")}
									<br />
									{$t("settings.autolaunch.tooltip.2", { PRODUCT_NAME })}
								{/if}
							</small></label
						>
						<div class="value">
							<input type="checkbox" bind:checked={$settings.autolaunch} id="settings-autolaunch" />
						</div>
					</div>
					<div class="setting">
						<label for="settings-background"
							>{$t("settings.background").replace(/:$/, "")}<small>{$t("settings.background.tooltip", { PRODUCT_NAME })}</small></label
						>
						<div class="value">
							<input type="checkbox" bind:checked={$settings.background} id="settings-background" />
						</div>
					</div>
					<div class="setting">
						<label for="settings-updatecheck">{$t("settings.updatecheck").replace(/:$/, "")}</label>
						<div class="value">
							<input type="checkbox" bind:checked={$settings.updatecheck} id="settings-updatecheck" />
						</div>
					</div>
					<div class="setting">
						<label for="settings-statistics">{$t("settings.statistics").replace(/:$/, "")}</label>
						<div class="value">
							<input type="checkbox" bind:checked={$settings.statistics} id="settings-statistics" />
						</div>
					</div>
				{:else if section.id === "devices" && $settings}
					<div class="setting">
						<label for="settings-brightness">{$t("settings.brightness").replace(/:$/, "")}</label>
						<div class="value">
							<input type="range" min="0" max="100" bind:value={$settings.brightness} id="settings-brightness" /><output for="settings-brightness"
								>{$settings.brightness}%</output
							>
						</div>
					</div>
					<div class="setting">
						<label for="settings-rotation">{$t("settings.rotation").replace(/:$/, "")}</label>
						<div class="value">
							<input type="range" min="0" max="270" step="90" bind:value={$settings.rotation} id="settings-rotation" /><output for="settings-rotation"
								>{$settings.rotation}°</output
							>
						</div>
					</div>
					<div class="setting">
						<label for="settings-sleep_timeout_minutes"
							>{$t("settings.sleep_timeout_minutes").replace(/:$/, "")}<small>{$t("settings.sleep_timeout_minutes.tooltip")}</small></label
						>
						<div class="value">
							<input
								type="number"
								min="0"
								bind:value={$settings.sleep_timeout_minutes}
								class="w-20 px-1 text-neutral-300 border border-neutral-600 rounded-lg"
								id="settings-sleep_timeout_minutes"
							/>
							<span class="text-neutral-400">{$t("settings.sleep_timeout_minutes.minutes")}</span>
						</div>
					</div>
					<div class="setting">
						<label for="settings-sleep_when_computer_locked"
							>{$t("settings.sleep_when_computer_locked").replace(/:$/, "")}<small>{$t("settings.sleep_when_computer_locked.tooltip")}</small></label
						>
						<div class="value">
							<input type="checkbox" bind:checked={$settings.sleep_when_computer_locked} id="settings-sleep_when_computer_locked" />
						</div>
					</div>
				{:else if section.id === "compatibility" && $settings}
					<div class="setting">
						<label for="settings-disableelgato">{$t("settings.disableelgato").replace(/:$/, "")}<small>{$t("settings.disableelgato.tooltip")}</small></label>
						<div class="value">
							<input type="checkbox" bind:checked={$settings.disableelgato} id="settings-disableelgato" />
						</div>
					</div>
					{#if !buildInfo?.split("</summary>")[0]?.includes("windows")}<div class="setting">
							<label for="settings-separatewine"
								>{$t("settings.separatewine").replace(/:$/, "")}<small>
									{$t("settings.separatewine.tooltip", { PRODUCT_NAME })}
								</small></label
							>
							<div class="value">
								<input type="checkbox" bind:checked={$settings.separatewine} id="settings-separatewine" />
							</div>
						</div>
					{/if}
					<div class="setting">
						<label for="settings-developer"
							>{$t("settings.developer").replace(/:$/, "")}<small>
								{$t("settings.developer.tooltip")}
							</small></label
						>
						<div class="value">
							<input type="checkbox" bind:checked={$settings.developer} id="settings-developer" />
						</div>
					</div>
				{:else if section.id === "files"}
					<p class="text-neutral-400">{$t("settings.backup_config.prompt")}</p>
					<div class="files">
						<button class="control" on:click={() => backupConfig()}>
							<ClockCounterClockwise size={18} />
							{$t("settings.backup_config.button")}
						</button>
						<button class="control" on:click={() => restoreConfig()}>
							<ClockClockwise size={18} />
							{$t("settings.restore_config.button")}
						</button>
						<button class="control" on:click={() => invoke("open_config_directory")}>
							<Gear size={18} />
							{$t("settings.open_config")}
						</button>
						<button class="control" on:click={() => invoke("open_log_directory")}>
							<Scroll size={18} />
							{$t("settings.open_logs")}
						</button>
					</div>
				{:else if section.id === "about"}
					<div class="my-4 text-neutral-400">{@html buildInfo ?? ""}</div>
					<div class="files">
						<button class="control" on:click={() => invoke("open_url", { url: "https://github.com/Flimando/MandoDeck" })}><Star size={18} />GitHub</button>
						<button class="control" on:click={() => invoke("open_url", { url: "https://github.com/sponsors/nekename" })}
							><Heart size={18} />GitHub Sponsors</button
						>
					</div>
				{/if}
			</section>
		{/key}
	</div>
</Popup>

<style>
	.preferences {
		margin: -20px;
		height: min(488px, calc(100vh - 104px));
		display: grid;
		grid-template-columns: clamp(164px, 22vw, 200px) minmax(0, 1fr);
	}
	.sections,
	section {
		overflow: auto;
		min-width: 0;
	}
	.sections {
		padding: 12px;
		background: var(--sidebar);
		border-right: 1px solid var(--line);
	}
	.sections button {
		display: flex;
		align-items: center;
		gap: 8px;
		text-align: left;
		color: var(--secondary);
		width: 100%;
		min-height: 40px;
		padding: 8px;
		border-radius: var(--radius);
		margin-bottom: 4px;
		overflow-wrap: anywhere;
	}
	.sections button:hover {
		background: var(--raised);
	}
	.sections button[aria-current] {
		background: var(--raised);
		box-shadow: inset 3px 0 var(--focus);
		color: white;
	}
	.sections :global(svg) {
		flex: none;
	}
	section {
		padding: 16px 28px;
	}
	h3 {
		font-size: 18px;
		font-weight: 600;
		margin: 8px 0 12px;
	}
	.setting {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 16px;
		padding: 14px 0;
		border-bottom: 1px solid var(--line);
	}
	label {
		cursor: pointer;
		font-weight: 500;
	}
	small {
		display: block;
		font-size: 13px;
		line-height: 18px;
		color: var(--secondary);
		margin-top: 4px;
		font-weight: 400;
	}
	.value {
		display: flex;
		align-items: center;
		gap: 8px;
		flex: none;
	}
	output {
		min-width: 40px;
		text-align: right;
		color: var(--signal);
	}
	.files {
		display: flex;
		flex-wrap: wrap;
		gap: 12px;
		margin-top: 24px;
	}
</style>
