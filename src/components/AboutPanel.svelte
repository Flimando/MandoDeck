<script lang="ts">
	import CaretDown from "phosphor-svelte/lib/CaretDown";
	import GithubLogo from "phosphor-svelte/lib/GithubLogo";
	import Heart from "phosphor-svelte/lib/Heart";
	import ArrowSquareOut from "phosphor-svelte/lib/ArrowSquareOut";
	import { invoke } from "@tauri-apps/api/core";
	import { PRODUCT_NAME } from "$lib/singletons";
	import { t } from "$lib/i18n";
	import type { BuildInfo } from "$lib/BuildInfo";
	import appIcon from "../../src-tauri/icons/icon.png";

	export let info: BuildInfo | undefined;
</script>

<div class="about">
	<div class="identity">
		<img src={appIcon} alt="" width="64" height="64" />
		<div>
			<h4>{PRODUCT_NAME}</h4>
			<p>{$t("about.description")}</p>
			{#if info}<span class="version">v{info.version}</span>{/if}
		</div>
	</div>

	{#if info}
		<dl class="build-info">
			<div><dt>{$t("about.build")}</dt><dd>{info.commit ?? $t("about.unknown")}</dd></div>
			<div><dt>{$t("about.platform")}</dt><dd>{info.target}</dd></div>
		</dl>
		<details>
			<summary>
				<span>{$t("about.dependencies")} <small>{info.dependencies.length}</small></span>
				<CaretDown size={16} />
			</summary>
			<ul>
				{#each info.dependencies as dependency}
					<li>{dependency}</li>
				{/each}
			</ul>
		</details>
	{/if}

	<div class="links">
		<button class="control" on:click={() => invoke("open_url", { url: "https://github.com/Flimando/MandoDeck" })}>
			<GithubLogo size={18} />GitHub<ArrowSquareOut size={14} />
		</button>
		<button class="control" on:click={() => invoke("open_url", { url: "https://github.com/sponsors/nekename" })}>
			<Heart size={18} />{$t("about.sponsor")}<ArrowSquareOut size={14} />
		</button>
	</div>
</div>

<style>
	.about { display: grid; gap: 16px; }
	.identity { display: flex; align-items: center; gap: 16px; padding: 18px; background: var(--sidebar); border: 1px solid var(--edge); border-radius: 8px; }
	.identity img { flex: none; object-fit: contain; }
	h4 { font-size: 24px; font-weight: 650; line-height: 1.25; }
	p { color: var(--secondary); margin: 4px 0 8px; }
	.version { color: var(--signal); font-size: 13px; font-weight: 600; }
	.build-info { margin: 0; border-top: 1px solid var(--edge); }
	.build-info div { display: grid; grid-template-columns: minmax(84px, 30%) minmax(0, 1fr); gap: 12px; padding: 11px 0; border-bottom: 1px solid var(--line); }
	dt { color: var(--secondary); }
	dd { margin: 0; overflow-wrap: anywhere; user-select: text; }
	details { border: 1px solid var(--edge); border-radius: var(--radius); min-width: 0; }
	summary { list-style: none; min-height: 44px; padding: 10px 12px; display: flex; align-items: center; justify-content: space-between; gap: 8px; border-radius: var(--radius); font-weight: 500; }
	summary::-webkit-details-marker { display: none; }
	summary:hover { background: var(--raised); }
	summary :global(svg) { flex: none; transition: transform var(--feedback); }
	details[open] summary :global(svg) { transform: rotate(180deg); }
	small { color: var(--muted); margin-left: 6px; font-size: 12px; font-weight: 400; }
	ul { list-style: none; margin: 0; padding: 8px 12px 12px; display: grid; grid-template-columns: repeat(auto-fit, minmax(min(180px, 100%), 1fr)); gap: 0 16px; border-top: 1px solid var(--line); }
	li { color: var(--secondary); font-size: 12px; padding: 5px 0; overflow-wrap: anywhere; user-select: text; }
	.links { display: flex; flex-wrap: wrap; gap: 8px; }
	.links button { min-height: 40px; }
	@media (prefers-reduced-motion: reduce) { summary :global(svg) { transition: none; } }
</style>
