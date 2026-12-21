/// <reference lib="deno.ns" />
import { ProfileOperationQueue } from "../src/lib/profileOperationQueue.ts";

function equal(actual: unknown, expected: unknown) {
	if (JSON.stringify(actual) !== JSON.stringify(expected)) throw new Error(`Expected ${JSON.stringify(expected)}, got ${JSON.stringify(actual)}`);
}

Deno.test("Rapid A -> B -> A switches are serialized without dropping the final A", async () => {
	const queue = new ProfileOperationQueue();
	const applied: string[] = [];
	let release!: () => void;
	const paused = new Promise<void>((resolve) => (release = resolve));
	const first = queue.run("deck", async () => {
		await paused;
		applied.push("B");
	});
	const second = queue.run("deck", () => Promise.resolve(applied.push("A")));
	await Promise.resolve();
	equal(applied, []);
	release();
	await Promise.all([first, second]);
	equal(applied, ["B", "A"]);
});

Deno.test("A failed write does not poison later writes and other devices are independent", async () => {
	const queue = new ProfileOperationQueue();
	let release!: () => void;
	const paused = new Promise<void>((resolve) => (release = resolve));
	const first = queue.run("deck-1", async () => {
		await paused;
		throw new Error("failed");
	});
	const recovered = queue.run("deck-1", () => Promise.resolve("recovered"));
	const independent = await queue.run("deck-2", () => Promise.resolve("independent"));
	equal(independent, "independent");
	release();
	equal(await first.catch((error) => error.message), "failed");
	equal(await recovered, "recovered");
});
