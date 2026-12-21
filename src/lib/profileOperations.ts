import { invoke } from "@tauri-apps/api/core";

import { ProfileOperationQueue } from "./profileOperationQueue.ts";

export const profileOperations = new ProfileOperationQueue();
export function switchProfile(device: string, id: string) {
	return profileOperations.run(device, () => invoke<void>("set_selected_profile", { device, id }));
}
