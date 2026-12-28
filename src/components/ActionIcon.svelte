<script context="module" lang="ts">
	// Monochrome library glyphs. The key renderer still uses the profile artwork.
	const paths = new Map([
		["com.amansprojects.starterpack.runcommand", "M3 4h18v16H3z M7 9l3 3-3 3 M13 15h4"],
		["com.amansprojects.starterpack.openurl", "M21.5 12a9.5 9.5 0 1 1-19 0 9.5 9.5 0 1 1 19 0Z M2.5 12h19 M12 2.5c-5.8 5-5.8 14 0 19 5.8-5 5.8-14 0-19Z"],
		[
			"com.amansprojects.starterpack.inputsimulation",
			"M2 5h20v14H2z M5 9h.1m3.4 0h.1m3.4 0h.1m3.4 0h.1m3.4 0h.1 M5 12h.1m3.4 0h.1m3.4 0h.1m3.4 0h.1m3.4 0h.1 M8 15h8",
		],
		["com.amansprojects.starterpack.switchprofile", "M4 8h16l-4-4 M20 16H4l4 4"],
		[
			"com.amansprojects.starterpack.devicebrightness",
			"M16.5 12a4.5 4.5 0 1 1-9 0 4.5 4.5 0 1 1 9 0Z M12 2v2m0 16v2M2 12h2m16 0h2M5 5l1.5 1.5m11 11L19 19M5 19l1.5-1.5m11-11L19 5",
		],
		["opendeck.keylogic", "M2 17h2V7h4v10h4V7h8v10h2"],
		["opendeck.multiaction", "M4 5l7 7-7 7 M12 5l7 7-7 7"],
		["opendeck.toggleaction", "M8 6h8a6 6 0 1 1 0 12H8A6 6 0 0 1 8 6Z M18 12a2 2 0 1 1-4 0 2 2 0 1 1 4 0Z"],
		["opendeck.page.previous", "M20 12H4l7-7 M4 12l7 7"],
		["opendeck.page.next", "M4 12h16l-7-7 M20 12l-7 7"],
		["opendeck.page.jump", "M5 3h14q2 0 2 2v14q0 2-2 2H5q-2 0-2-2V5q0-2 2-2Z M10 10l3-2v8"],
	]);
</script>

<script lang="ts">
	import type { Action } from "$lib/Action";
	import { getImage } from "$lib/rendererHelper";

	export let action: Action;
	export let controller = "Keypad";
</script>

{#if paths.has(action.uuid)}
	<svg
		width="20"
		height="20"
		viewBox="0 0 24 24"
		fill="none"
		stroke="currentColor"
		stroke-width="1.65"
		stroke-linecap="round"
		stroke-linejoin="round"
		aria-hidden="true"
	>
		<path d={paths.get(action.uuid)} />
	</svg>
{:else}
	<img
		src={getImage(controller === "Encoder" ? action.encoder?.icon : action.icon, action.icon)}
		alt=""
		class="size-5 object-contain rounded-sm"
		draggable="false"
		loading="lazy"
	/>
{/if}
