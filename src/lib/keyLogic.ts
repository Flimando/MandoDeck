import type { Action } from "./Action.ts";
import { pageKey } from "./pages.ts";

export const keyLogic = "opendeck.keylogic";
export function isParent(uuid: string) {
	return uuid === keyLogic || uuid === "opendeck.toggleaction" || uuid === "opendeck.multiaction";
}

export function acceptsChild(parent: string, action: Action) {
	if (!action.controllers.includes("Keypad") || pageKey(action.uuid)) return false;
	if (isParent(action.uuid) || action.plugin === "opendeck") {
		return parent === keyLogic && action.plugin === "opendeck" && action.uuid === "opendeck.multiaction";
	}
	return parent !== "opendeck.multiaction" || action.supported_in_multi_actions;
}

export type Pattern = { presses: number; hold: boolean };
export type LogicSettings = { gapMs: number; holdMs: number; patterns: Record<number, Pattern> };
export type LogicChange = { gapMs: number } | { holdMs: number } | { assign: { index: number; pattern: Pattern } };

export const patterns = [1, 2, 3, 4, 5].flatMap((presses) => [
	{ presses, hold: false },
	{ presses, hold: true },
]);

export function childIndex(context: string) {
	return Number(context.split(".").pop());
}

export function patternId(pattern: Pattern) {
	return (pattern.presses - 1) * 2 + Number(pattern.hold);
}

export function patternLabel(pattern: Pattern, t: (key: string, vars?: { n: number }) => string) {
	if (pattern.hold) return pattern.presses === 1 ? t("logic.hold") : t("logic.thenHold", { n: pattern.presses - 1 });
	if (pattern.presses === 1) return t("logic.single");
	if (pattern.presses === 2) return t("logic.double");
	return t("logic.taps", { n: pattern.presses });
}
