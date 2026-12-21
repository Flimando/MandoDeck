import type { ActionInstance } from "./ActionInstance.ts";

export function isSwitchProfile(instance: ActionInstance | undefined): boolean {
	return instance?.action.plugin === "com.amansprojects.starterpack.sdPlugin" && instance.action.uuid === "com.amansprojects.starterpack.switchprofile";
}

export type ProfileField = "profile" | "anticlockwise" | "clockwise";
export function storedTarget(settings: Record<string, unknown> | null | undefined, field: string, fallback: string): string {
	const value = settings?.[field];
	return typeof value === "string" && value.length ? value : fallback;
}
