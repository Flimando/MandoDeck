import { moveOption, matchOption } from "../src/lib/pickerNavigation.ts";
import { storedTarget } from "../src/lib/switchProfile.ts";

function equal(actual: unknown, expected: unknown) {
	if (actual !== expected) throw new Error(`Expected ${expected}, got ${actual}`);
}

Deno.test("keyboard navigation wraps and handles the empty list", () => {
	equal(moveOption(3, -1, 1), 0);
	equal(moveOption(3, -1, -1), 2);
	equal(moveOption(3, 2, 1), 0);
	equal(moveOption(3, 0, -1), 2);
	equal(moveOption(0, -1, 1), -1);
});

Deno.test("typeahead matches case-insensitively and cycles identical prefixes", () => {
	const labels = ["Default", "Studio", "Streaming"];
	equal(matchOption(labels, "s", 0), 1);
	equal(matchOption(labels, "S", 1), 2);
	equal(matchOption(labels, "str", 0), 2);
	equal(matchOption(labels, "q", 2), -1);
});

Deno.test("existing settings preserve saved profile IDs and handle defaults", () => {
	equal(storedTarget({ profile: "Studio/Live" }, "profile", "Default"), "Studio/Live");
	equal(storedTarget({ profile: null }, "profile", "Default"), "Default");
	equal(storedTarget({}, "device", "device-a"), "device-a");
});
