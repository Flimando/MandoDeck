<script lang="ts">
	import Question from "phosphor-svelte/lib/Question";
	let show = false;
	let x = 0,
		y = 0;
	function reveal(event: Event) {
		const rect = (event.currentTarget as HTMLElement).getBoundingClientRect();
		x = Math.max(12, Math.min(rect.left, innerWidth - 332));
		y = rect.bottom + 8;
		show = true;
	}
</script>

<button class="icon-button" on:focus={reveal} on:blur={() => (show = false)} on:mouseenter={reveal} on:mouseleave={() => (show = false)}>
	<Question size={18} />
	<span
		class:sr-only={!show}
		class:tip={show}
		style:left={x + "px"}
		style:top={y + "px"}
		style:transform={y > innerHeight - 144 ? "translateY(calc(-100% - 48px))" : ""}><slot /></span
	>
</button>

<style>
	.tip {
		position: fixed;
		z-index: 5;
		width: 320px;
		text-align: left;
		background: var(--raised);
		padding: 12px;
		border: 1px solid var(--edge);
		border-radius: 8px;
		font-size: 13px;
		line-height: 18px;
		font-weight: 400;
		pointer-events: none;
		box-shadow: 0 4px 16px #0004;
	}
</style>
