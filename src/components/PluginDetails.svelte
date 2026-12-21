<script lang="ts">
	import X from "phosphor-svelte/lib/X";

	import ArrowSquareOut from "phosphor-svelte/lib/ArrowSquareOut";
	import DownloadSimple from "phosphor-svelte/lib/DownloadSimple";
	import Robot from "phosphor-svelte/lib/Robot";
	import Popup from "./Popup.svelte";

	import { t } from "$lib/i18n.ts";
	import "$lib/shims.ts";

	import { invoke } from "@tauri-apps/api/core";
	import { onMount } from "svelte";

	export let id: string;
	export let details: { repository: string; name: string; author: string; download_url: string | undefined; flags?: { ai_assisted?: boolean } };
	let readme = `<strong>${$t("plugin_details.loading")}</strong>`;
	let downloadCount = 0;

	export let install: () => void;
	export let close: () => void;

	// @ts-expect-error
	const fetch = window.fetchNative ?? window.fetch;

	async function getReadme(repo: string): Promise<string> {
		// Only plugin details need the Markdown renderer.
		const [{ default: DOMPurify }, { Marked }, { default: markedAlert }, { baseUrl }] = await Promise.all([
			import("dompurify"),
			import("marked"),
			import("marked-alert"),
			import("marked-base-url"),
		]);
		const urls = [
			"https://raw.githubusercontent.com/" + repo + "/main/README.md",
			"https://raw.githubusercontent.com/" + repo + "/main/readme.md",
			"https://raw.githubusercontent.com/" + repo + "/master/README.md",
			"https://raw.githubusercontent.com/" + repo + "/master/readme.md",
		];
		for (const url of urls) {
			const response = await fetch(url).catch(() => null);
			if (response?.ok) {
				const parser = new Marked(markedAlert(), baseUrl(url));
				// Markdown can generate HTML and unsafe URI attributes. Sanitize
				// the result, never just the Markdown source.
				return DOMPurify.sanitize(await parser.parse(await response.text()), { FORBID_TAGS: ["style", "form", "iframe"] });
			}
		}
		return DOMPurify.sanitize(await new Marked().parse($t("plugin_details.readme.not_found", { repo })));
	}

	function handleReadmeClick(event: MouseEvent | KeyboardEvent) {
		if (event instanceof KeyboardEvent && event.key !== "Enter") return;
		const link = (event.target as Element | null)?.closest<HTMLAnchorElement>("a[href]");
		if (!link) return;
		event.preventDefault();
		if (link.protocol === "https:" || link.protocol === "http:") window.open(link.href);
	}

	onMount(async () => {
		const repo = details.repository.split("/")[3] + "/" + details.repository.split("/")[4];

		readme = await getReadme(repo).catch(() => $t("ui.failure"));

		const releasesResponse = await fetch("https://api.github.com/repos/" + repo + "/releases").catch(() => null);
		if (!releasesResponse?.ok) return;
		const releases = await releasesResponse.json();
		for (const release of releases) {
			for (const asset of release.assets) {
				downloadCount += asset.download_count;
			}
		}
	});
</script>

<Popup show label={$t("plugin_details.title", { name: details.name })}>
	<button class="close-button" on:click={close} aria-label={$t("settings.close")}><X size={18} /></button>
	<div class="flex flex-row items-start">
		<img src={"https://openactionapi.github.io/plugins/icons/" + id + ".png"} alt={details.name} class="size-24 rounded-2xl" />
		<div class="flex flex-col justify-center ml-5">
			<div class="text-xl text-neutral-200">{details.name}</div>
			<div class="flex items-center mt-2 text-sm text-neutral-400">
				<span class="mr-2">{$t("plugin_details.by")}</span>
				<img src={"https://avatars.githubusercontent.com/" + details.repository.split("/")[3]} alt="Author avatar" class="size-7 mr-1.5 rounded-full" />
				<a
					target="_blank"
					href={"https://github.com/" + details.repository.split("/")[3]}
					on:click={() => window.open("https://github.com/" + details.repository.split("/")[3])}
					class="underline"
				>
					{details.author}
					{#if details.repository.split("/")[3] != details.author}
						({details.repository.split("/")[3]})
					{/if}
				</a>
				{#if details.flags?.ai_assisted}
					<Robot size="20" class="ml-1.5 text-yellow-500" />
				{/if}
			</div>

			<div class="flex flex-row items-center mt-3">
				<button on:click={install} class="primary">
					{$t("plugin_details.install")}
				</button>

				<button
					on:click={() => invoke("open_url", { url: details.download_url ?? details.repository + "/releases/latest" })}
					class="control ml-2"
					aria-label={$t("plugin_details.download_latest")}
				>
					<ArrowSquareOut size={18} />
				</button>

				{#if downloadCount}
					<div class="flex flex-row ml-6 text-neutral-300">
						<span class="mr-1 text-sm">{downloadCount}</span>
						<DownloadSimple size={18} />
					</div>
				{/if}
			</div>
		</div>
	</div>

	<!-- svelte-ignore a11y-no-noninteractive-element-interactions -->
	<div class="mt-6 pt-5 plugin-readme text-neutral-400 border-t border-neutral-600" on:click={handleReadmeClick} on:keyup={handleReadmeClick} role="region">
		{@html readme}
	</div>
</Popup>
