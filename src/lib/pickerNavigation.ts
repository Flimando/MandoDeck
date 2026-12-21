/** Pure keyboard navigation for the select-only combobox. */
export function moveOption(count: number, active: number, direction: number): number {
	if (!count) return -1;
	return active < 0 ? (direction > 0 ? 0 : count - 1) : (active + direction + count) % count;
}

export function matchOption(labels: string[], query: string, active: number): number {
	const search = query.toLocaleLowerCase();
	for (let offset = 1; offset <= labels.length; offset++) {
		const index = (active + offset + labels.length) % labels.length;
		if (labels[index].toLocaleLowerCase().startsWith(search)) return index;
	}
	return -1;
}
