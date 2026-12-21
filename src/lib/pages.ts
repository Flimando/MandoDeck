import type { Action } from "./Action.ts";
import type { ActionInstance } from "./ActionInstance.ts";

// Page 1 is the original profile. "~" cannot be entered in profile names.
// A suffix keeps folder profiles within OpenDeck's single directory level.
// Legacy numbered IDs remain readable. New IDs have a permanent UUID so a
// deleted page can never become the destination of an old jump again.
const suffix = /~md-page-([2-9]|[1-9]\d+)(?:~([a-f0-9]{8}-[a-f0-9]{4}-[a-f0-9]{4}-[a-f0-9]{4}-[a-f0-9]{12}))?$/;
export function rootId(id: string) {
	return id.replace(suffix, "");
}
// Only top-level profiles belong in the picker, settings and application mappings.
export function profileFolders(ids: string[]) {
	const groups = new Map<string, string[]>();
	for (const id of ids.filter((id) => id === rootId(id)).sort((a, b) => a.localeCompare(b, undefined, { numeric: true }))) {
		const folder = id.includes("/") ? id.split("/")[0] : "";
		if (!groups.has(folder)) groups.set(folder, []);
		groups.get(folder)!.push(id);
	}
	return [...groups].sort(([a], [b]) => a.localeCompare(b));
}
export function pageNumber(id: string) {
	return Number(id.match(suffix)?.[1] ?? 1);
}
export function pageId(id: string, page: number, token?: string) {
	return rootId(id) + (page === 1 ? "" : `~md-page-${page}${token ? "~" + token : ""}`);
}
export function newPageId(id: string, page: number) {
	return pageId(id, page, crypto.randomUUID());
}
// The jump stores the suffix, not the root, so duplication/renaming preserves it.
export function pageToken(id: string) {
	return id.match(suffix)?.[0].slice("~md-page-".length) ?? "1";
}
export function rebasePage(id: string, newRoot: string) {
	return rootId(newRoot) + id.slice(rootId(id).length);
}
export function pagesFor(ids: string[], id: string) {
	const root = rootId(id);
	return [...new Set(ids.filter((item) => rootId(item) === root))].sort((a, b) => pageNumber(a) - pageNumber(b) || (a < b ? -1 : a > b ? 1 : 0));
}
export const pageKeys = ["previous", "next", "jump"] as const;
export type PageKey = (typeof pageKeys)[number];
export function pageKey(uuid: string) {
	return pageKeys.find((key) => uuid === "opendeck.page." + key);
}
export function destination(ids: string[], active: string, instance: ActionInstance) {
	const pages = pagesFor(ids, active);
	const key = pageKey(instance.action.uuid);
	const index = pages.indexOf(active);
	if (!key || index < 0) return;
	if (key === "jump") return pages.find((id) => pageToken(id) === instance.states[0]?.name);
	return pages[(index + (key === "next" ? 1 : -1) + pages.length) % pages.length];
}
export function pageAction(key: PageKey, name: string): Action {
	const icon = `opendeck/page-${key}.svg`;
	return {
		uuid: "opendeck.page." + key,
		plugin: "opendeck",
		icon,
		name,
		tooltip: name,
		controllers: ["Keypad"],
		supported_in_multi_actions: false,
		visible_in_action_list: true,
		property_inspector: "",
		states: [
			{
				image: icon,
				image_override: null,
				image_scale: 100,
				background_colour: "#000000",
				// State name stores the destination separately from the editable key title.
				name: key === "jump" ? "1" : "",
				text: key === "jump" ? "1" : "",
				text_override: null,
				show: true,
				family: "Liberation Sans",
				size: 19,
				style: "Bold",
				underline: false,
				colour: "#ffffff",
				stroke_colour: "#000000",
				stroke_size: 1,
				alignment: "middle",
			},
		],
	};
}
