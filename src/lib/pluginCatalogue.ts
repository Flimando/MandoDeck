// Keep remote icon decoding and DOM work bounded independently of catalogue size.
export const PLUGINS_PER_PAGE = 32;

export function cataloguePage<T>(items: readonly T[], requestedPage: number, pageSize = PLUGINS_PER_PAGE) {
	const pageCount = Math.max(1, Math.ceil(items.length / pageSize));
	const page = Math.max(0, Math.min(requestedPage, pageCount - 1));
	const start = page * pageSize;
	const end = Math.min(start + pageSize, items.length);
	return { page, pageCount, start, end, items: items.slice(start, end) };
}

// list_plugins returns filesystem order, which is not guaranteed to be stable.
export function sortInstalledPlugins<T extends { id: string; builtin: boolean; has_settings_interface: boolean }>(items: T[]): T[] {
	return [...items].sort((a, b) => Number(b.builtin) - Number(a.builtin) || Number(b.has_settings_interface) - Number(a.has_settings_interface) || a.id.localeCompare(b.id));
}
