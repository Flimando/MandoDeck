import { derived } from "svelte/store";
import { locale, t } from "./i18n.ts";
import { localisations } from "./settings.ts";
import { keyLogic } from "./keyLogic.ts";
import { pageKey } from "./pages.ts";
import type { Action } from "./Action.ts";

const builtIns = new Set([
	"com.amansprojects.starterpack.runcommand",
	"com.amansprojects.starterpack.openurl",
	"com.amansprojects.starterpack.inputsimulation",
	"com.amansprojects.starterpack.switchprofile",
	"com.amansprojects.starterpack.devicebrightness",
	"opendeck.multiaction",
	"opendeck.toggleaction",
]);

export const actionLabel = derived([localisations, locale, t], ([$localisations, $locale, $t]) => (action: Action) => {
	if (action.uuid === keyLogic) return $t("logic.title");
	const key = pageKey(action.uuid);
	if (key) return $t("pages." + key);
	const translated = $localisations?.[action.plugin]?.[action.uuid]?.Name;
	if (translated) return translated;
	if ($locale === "de" && builtIns.has(action.uuid)) return $t("actions." + action.uuid.split(".").pop());
	return action.name;
});
