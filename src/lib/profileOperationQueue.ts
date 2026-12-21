// Keep UI requests ordered per device, even when a previous operation fails.
// Hardware page navigation is serialized independently by the backend locks.
export class ProfileOperationQueue {
	private pending = new Map<string, Promise<void>>();
	run<T>(device: string, operation: () => Promise<T>): Promise<T> {
		const previous = this.pending.get(device) ?? Promise.resolve();
		const result = previous.then(operation);
		const tail = result.then(() => undefined, () => undefined);
		this.pending.set(device, tail);
		void tail.then(() => {
			if (this.pending.get(device) === tail) this.pending.delete(device);
		});
		return result;
	}
}
