<script lang="ts">
	export let folders: [string, string[]][];
	export let value: string;
	export let label: string;
	export let onPick: (id: string) => void;
	export let placeholder = "";
</script>

<select
	{value}
	title={value || label}
	aria-label={label}
	on:change={(event) => {
		const id = event.currentTarget.value;
		event.currentTarget.value = value;
		onPick(id);
	}}
>
	{#if placeholder}<option disabled value="">{placeholder}</option>{/if}
	{#each folders as [folder, profiles]}
		{#if folder}
			<optgroup label={folder}>
				{#each profiles as id}<option value={id}>{id.split("/")[1]}</option>{/each}
			</optgroup>
		{:else}
			{#each profiles as id}<option value={id}>{id}</option>{/each}
		{/if}
	{/each}
</select>
