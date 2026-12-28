/// <reference lib="deno.ns" />
import { acceptsChild, childIndex, isParent, keyLogic, patternId, patternLabel, patterns } from "../src/lib/keyLogic.ts";
import { pageAction } from "../src/lib/pages.ts";

const multi = "opendeck.multiaction";
const toggle = "opendeck.toggleaction";
const page = pageAction("next", "Next page");

Deno.test("Key Logic is a top-level key action and accepts Multi Action in one direction only", () => {
	for (const uuid of [keyLogic, multi, toggle]) {
		if (!isParent(uuid)) throw new Error(uuid);
		for (const parent of [keyLogic, multi, toggle]) {
			const allowed = parent === keyLogic && uuid === multi;
			if (acceptsChild(parent, { ...page, uuid }) !== allowed) throw new Error(parent + " / " + uuid);
		}
	}
	if (acceptsChild(keyLogic, page)) throw new Error("Page keys must stay standalone");
});

Deno.test("Nested steps keep plugin controller and Multi Action restrictions", () => {
	const action = { ...page, plugin: "example", uuid: "example.input" };
	if (!acceptsChild(keyLogic, action) || acceptsChild(multi, action)) throw new Error("Wrong parent");
	if (!acceptsChild(multi, { ...action, supported_in_multi_actions: true })) throw new Error("Missing step");
	if (acceptsChild(keyLogic, { ...action, controllers: ["Encoder"] })) throw new Error("Encoder action on key");
});

Deno.test("Pattern menu identifies every tap and hold by its final press", () => {
	const translate = (key: string, vars?: { n: number }) => key + (vars?.n ?? "");
	const labels = patterns.map((p) => patternLabel(p, translate));
	if (new Set(labels).size !== 10 || patterns.some((item, index) => patternId(item) !== index)) throw new Error("Ambiguous menu");
	if (labels[3] !== "logic.thenHold1" || labels[4] !== "logic.taps3") throw new Error("Wrong press count");
	if (childIndex("sd-test.Studio/Live.Keypad.0.13") !== 13) throw new Error("Wrong child index");
});
