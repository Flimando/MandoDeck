<script lang="ts">
	import Plugs from "phosphor-svelte/lib/Plugs";
	import ArrowClockwise from "phosphor-svelte/lib/ArrowClockwise";

	import { t } from "$lib/i18n";
	import { PRODUCT_NAME } from "$lib/singletons";

	import { invoke } from "@tauri-apps/api/core";
	import type { BuildInfo } from "$lib/BuildInfo";

	let buildInfo: BuildInfo | undefined;
	invoke<BuildInfo>("get_build_info").then((info) => (buildInfo = info)).catch(console.error);
</script>

<div class="flex flex-col justify-center items-center w-full h-full text-center text-neutral-300">
	<div class="w-96 text-sm">
		<Plugs class="mx-auto mb-4 text-neutral-400" size={44} />
		<h2 class="text-lg font-medium mb-4">{$t("no_devices_detected.title")}</h2>
		<p class="mb-2 text-neutral-400">{$t("no_devices_detected.check_connection")}</p>
		{#if buildInfo?.os === "linux"}
			<p class="mb-2 text-neutral-400">{$t("no_devices_detected.check_udev")}</p>
		{/if}
		<p class="mb-4 text-neutral-400">{$t("no_devices_detected.install_plugin")}</p>
		<button class="control" on:click={() => invoke("restart")}>
			<ArrowClockwise size={18} />{$t("no_devices_detected.restart", { PRODUCT_NAME })}
		</button>
	</div>
</div>
