<script lang="ts">
  import { Dialog } from 'bits-ui'
  import type { Todo } from './api'

  let { todo, onSave }: { todo: Todo; onSave: (title: string) => Promise<void> } = $props()

  let open = $state(false)
  let title = $state('')
  let error = $state('')
  let saving = $state(false)

  function handleOpenChange(isOpen: boolean) {
    if (isOpen) {
      title = todo.title
      error = ''
    }
  }

  async function submit(event: SubmitEvent) {
    event.preventDefault()
    saving = true
    error = ''
    try {
      await onSave(title)
      open = false
    } catch (e) {
      error = (e as Error).message
    } finally {
      saving = false
    }
  }
</script>

<Dialog.Root bind:open onOpenChange={handleOpenChange}>
  <Dialog.Trigger
    class="btn px-3 text-stone-600 hover:bg-stone-100"
    aria-label={`Ubah ${todo.title}`}
  >
    Ubah
  </Dialog.Trigger>
  <Dialog.Portal>
    <Dialog.Overlay class="overlay" />
    <Dialog.Content class="modal">
      <Dialog.Title class="text-lg font-semibold">Ubah todo</Dialog.Title>
      <form class="mt-4" onsubmit={submit}>
        <label class="mb-1.5 block text-sm font-medium" for="edit-title">Judul</label>
        <input id="edit-title" class="field" bind:value={title} />
        {#if error}
          <p class="mt-2 text-sm text-red-700" role="alert">{error}</p>
        {/if}
        <div class="mt-6 flex justify-end gap-2">
          <Dialog.Close type="button" class="btn btn-secondary">Batal</Dialog.Close>
          <button class="btn btn-primary" disabled={saving || !title.trim()}>Simpan</button>
        </div>
      </form>
    </Dialog.Content>
  </Dialog.Portal>
</Dialog.Root>
