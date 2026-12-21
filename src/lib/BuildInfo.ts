export interface BuildInfo {
	version: string;
	commit: string | null;
	target: string;
	os: string;
	dependencies: string[];
}
