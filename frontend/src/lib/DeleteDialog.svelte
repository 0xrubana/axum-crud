<script lang="ts">
  import { AlertDialog } from 'bits-ui'
  import type { Todo } from './api'

  let { todo, onDelete }: { todo: Todo; onDelete: () => Promise<void> } = $props()

  let open = $state(false)
  let error = $state('')
  let deleting = $state(false)

  async function confirm() {
    deleting = true
    error = ''
    try {
      await onDelete()
      open = false
    } catch (e) {
      error = (e as Error).message
    } finally {
      deleting = false
    }
  }
</script>

<AlertDialog.Root bind:open onOpenChange={() => (error = '')}>
  <AlertDialog.Trigger
    class="btn px-3 text-red-700 hover:bg-red-50"
    aria-label={`Hapus ${todo.title}`}
  >
    Hapus
  </AlertDialog.Trigger>
  <AlertDialog.Portal>
    <AlertDialog.Overlay class="overlay" />
    <AlertDialog.Content class="modal">
      <AlertDialog.Title class="text-lg font-semibold">Hapus todo ini?</AlertDialog.Title>
      <AlertDialog.Description class="mt-2 text-sm wrap-anywhere text-stone-600">
        “{todo.title}” akan dihapus permanen.
      </AlertDialog.Description>
      {#if error}
        <p class="mt-2 text-sm text-red-700" role="alert">{error}</p>
      {/if}
      <div class="mt-6 flex justify-end gap-2">
        <AlertDialog.Cancel class="btn btn-secondary">Batal</AlertDialog.Cancel>
        <button class="btn btn-danger" disabled={deleting} onclick={confirm}>Hapus</button>
      </div>
    </AlertDialog.Content>
  </AlertDialog.Portal>
</AlertDialog.Root>
