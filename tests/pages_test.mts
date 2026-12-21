/// <reference lib="deno.ns" />
import type { ActionInstance } from "../src/lib/ActionInstance.ts";
import { destination, pageAction, pageId, pageKey, pageNumber, pagesFor, profileFolders, rootId, type PageKey } from "../src/lib/pages.ts";

const root = "Studio/Streaming";
const second = pageId(root, 2);
const tenth = pageId(root, 10);
const ids = [tenth, "Desktop", second, second, root, pageId("Desktop", 3)];

function key(type: PageKey): ActionInstance {
	const action = pageAction(type, type);
	return { action, context: "sd-test.Studio/Streaming.Keypad.0.0", children: null, current_state: 0, states: structuredClone(action.states), settings: {} };
}

Deno.test("Page 1 keeps the original profile name and folder", () => {
	equal(pageId(second, 1), root);
	equal(pageId(second, 10), tenth);
	equal(pageNumber(tenth), 10);
	equal(rootId("Studio/Page 2"), "Studio/Page 2");
	equal(rootId("Default~md-page-2 copy"), "Default~md-page-2 copy");
	equal(
		ids.filter((id) => id === rootId(id)),
		["Desktop", root],
	);
});

Deno.test("Quick switch, profile settings and application assignments share a page-free list", () => {
	const groups = new Map(profileFolders([...ids, "Desktop 10", "Desktop 2"]));
	equal([...groups.keys()], ["", "Studio"]);
	equal(groups.get(""), ["Desktop", "Desktop 2", "Desktop 10"]);
	equal(groups.get("Studio"), [root]);
});

Deno.test("Pages stay in their own profile and sort numerically even with missing numbers and backup files", () => {
	equal(pagesFor(ids, second), [root, second, tenth]);
	equal(pagesFor(ids, "Desktop"), ["Desktop", pageId("Desktop", 3)]);
});

Deno.test("Previous and next wrap within a profile", () => {
	equal(destination(ids, root, key("previous")), tenth);
	equal(destination(ids, second, key("next")), tenth);
	equal(destination(ids, tenth, key("next")), root);
	equal(destination([root], root, key("next")), root);
});

Deno.test("Jump survives title edits, reload and duplication, and never creates missing pages", () => {
	const jump = key("jump");
	jump.states[0].name = "10";
	jump.states[0].text = "Audio";
	const saved = JSON.parse(JSON.stringify(jump));
	equal(destination(ids, second, saved), tenth);
	const copy = pagesFor(ids, root).map((id) => pageId("Copy", pageNumber(id)));
	equal(destination(copy, "Copy", saved), pageId("Copy", 10));
	equal(
		destination(
			ids.filter((id) => id !== tenth),
			root,
			saved,
		),
		undefined,
	);
	equal(pageKey("com.amansprojects.starterpack.switchprofile"), undefined);
});

function equal(actual: string | string[] | number | undefined, expected: typeof actual) {
	if (JSON.stringify(actual) !== JSON.stringify(expected)) {
		throw new Error(`Expected ${JSON.stringify(expected)}, got ${JSON.stringify(actual)}`);
	}
}
