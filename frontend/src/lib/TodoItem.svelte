<script lang="ts">
  import { Checkbox } from 'bits-ui'
  import type { Todo } from './api'
  import DeleteDialog from './DeleteDialog.svelte'
  import EditDialog from './EditDialog.svelte'

  interface Props {
    todo: Todo
    onToggle: (completed: boolean) => void
    onRename: (title: string) => Promise<void>
    onDelete: () => Promise<void>
  }

  let { todo, onToggle, onRename, onDelete }: Props = $props()
</script>

<li class="flex items-center gap-3 px-4 py-2.5">
  <Checkbox.Root
    bind:checked={() => todo.completed, onToggle}
    aria-label={`Selesai: ${todo.title}`}
    class="flex size-6 shrink-0 items-center justify-center rounded-md border border-stone-400 bg-white text-white focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-teal-700 data-[state=checked]:border-teal-700 data-[state=checked]:bg-teal-700"
  >
    {#snippet children({ checked })}
      {#if checked}
        <svg class="size-4" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="2.5" aria-hidden="true">
          <path d="m3 8.5 3.5 3.5L13 4.5" stroke-linecap="round" stroke-linejoin="round" />
        </svg>
      {/if}
    {/snippet}
  </Checkbox.Root>
  <span class={['min-w-0 flex-1 wrap-anywhere', todo.completed && 'text-stone-500 line-through']}>
    {todo.title}
  </span>
  <div class="flex shrink-0">
    <EditDialog {todo} onSave={onRename} />
    <DeleteDialog {todo} {onDelete} />
  </div>
</li>
