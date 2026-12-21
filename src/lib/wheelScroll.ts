// WebKitGTK can fall behind on free-spinning wheels. Apply the full distance
// once per frame, without starting a new native scroll animation per tick.
export function wheelScroll(root: HTMLElement) {
	if (!navigator.userAgent.includes("Linux") || !navigator.userAgent.includes("AppleWebKit") || navigator.userAgent.includes("Chrome/")) return;

	const pending = new Map<HTMLElement, number>();
	let frame: number | undefined;

	function flush() {
		frame = undefined;
		for (const [panel, delta] of pending) {
			if (panel.isConnected) panel.scrollTop += delta;
		}
		pending.clear();
	}

	function onWheel(event: WheelEvent) {
		if (!event.cancelable || event.defaultPrevented || event.ctrlKey || event.metaKey || event.altKey || event.shiftKey) return;
		const { deltaMode, deltaX, deltaY } = event;
		if (deltaX || !deltaY || !(event.target instanceof Element)) return;
		if (event.target.closest("input, textarea, select, [contenteditable]")) return;

		// Prefer the innermost scrollable panel and allow chaining at its edges.
		for (let node: Element | null = event.target; node && node !== root; node = node.parentElement) {
			if (!(node instanceof HTMLElement)) continue;
			const max = node.scrollHeight - node.clientHeight;
			if (max <= 0) continue;
			const style = getComputedStyle(node);
			if (style.overflowY !== "auto" && style.overflowY !== "scroll") continue;

			let unit = 1;
			if (deltaMode === WheelEvent.DOM_DELTA_LINE) unit = parseFloat(style.lineHeight) || 20;
			if (deltaMode === WheelEvent.DOM_DELTA_PAGE) unit = node.clientHeight;
			const top = node.scrollTop;
			const current = top + (pending.get(node) ?? 0);
			const next = Math.max(0, Math.min(max, current + deltaY * unit));
			if (next === current && !pending.has(node)) continue;

			event.preventDefault();
			// Clamp each tick so reversing at an edge responds immediately.
			pending.set(node, next - top);
			frame ??= requestAnimationFrame(flush);
			return;
		}
	}

	root.addEventListener("wheel", onWheel, { passive: false });
	return {
		destroy() {
			root.removeEventListener("wheel", onWheel);
			if (frame !== undefined) cancelAnimationFrame(frame);
			pending.clear();
		},
	};
}
