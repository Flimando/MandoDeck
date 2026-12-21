import { cataloguePage, PLUGINS_PER_PAGE, sortInstalledPlugins } from "../src/lib/pluginCatalogue.ts";

Deno.test("catalogue render size stays bounded for a large archive", () => {
	const items = Array.from({ length: 2500 }, (_, i) => i);
	for (let page = 0; page < Math.ceil(items.length / PLUGINS_PER_PAGE); page++) {
		const result = cataloguePage(items, page);
		if (result.items.length > PLUGINS_PER_PAGE || result.items[0] !== result.start) throw Error("wrong page");
	}
	const last = cataloguePage(items, 999);
	if (last.end !== items.length || last.items.at(-1) !== 2499) throw Error("last page is unreachable");
});

Deno.test("catalogue page clamps after search or empty results", () => {
	const result = cataloguePage(["match"], 30);
	if (result.page !== 0 || result.items[0] !== "match") throw Error("search did not reset page");
	if (cataloguePage([], -1).items.length !== 0) throw Error("empty page expected");
});

Deno.test("installed ordering does not depend on filesystem enumeration", () => {
	const items = [
		{ id: "c", builtin: false, has_settings_interface: false },
		{ id: "b", builtin: false, has_settings_interface: true },
		{ id: "a", builtin: true, has_settings_interface: false },
	];
	if (sortInstalledPlugins(items).map((p) => p.id).join("") !== "abc") throw Error("bad order");
	if (JSON.stringify(sortInstalledPlugins(items)) !== JSON.stringify(sortInstalledPlugins([...items].reverse()))) throw Error("unstable order");
});
