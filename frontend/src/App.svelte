<script lang="ts">
  import { RadioGroup } from 'bits-ui'
  import { onMount } from 'svelte'
  import * as api from './lib/api'
  import type { Todo } from './lib/api'
  import TodoItem from './lib/TodoItem.svelte'

  const filters = [
    { value: 'all', label: 'Semua' },
    { value: 'active', label: 'Aktif' },
    { value: 'completed', label: 'Selesai' },
  ]

  let todos = $state<Todo[]>([])
  let status = $state<'loading' | 'ready' | 'failed'>('loading')
  let filter = $state('all')
  let newTitle = $state('')
  let creating = $state(false)
  let error = $state('')

  const remaining = $derived(todos.filter((t) => !t.completed).length)
  const visible = $derived(
    filter === 'all' ? todos : todos.filter((t) => t.completed === (filter === 'completed')),
  )

  async function load() {
    status = 'loading'
    error = ''
    try {
      todos = await api.listTodos()
      status = 'ready'
    } catch (e) {
      error = (e as Error).message
      status = 'failed'
    }
  }

  async function create(event: SubmitEvent) {
    event.preventDefault()
    creating = true
    error = ''
    try {
      todos.push(await api.createTodo(newTitle))
      newTitle = ''
      if (filter === 'completed') filter = 'all'
    } catch (e) {
      error = (e as Error).message
    } finally {
      creating = false
    }
  }

  async function update(id: number, changes: Partial<Omit<Todo, 'id'>>) {
    const updated = await api.updateTodo(id, changes)
    todos = todos.map((t) => (t.id === id ? updated : t))
  }

  async function toggle(id: number, completed: boolean) {
    error = ''
    try {
      await update(id, { completed })
    } catch (e) {
      error = (e as Error).message
    }
  }

  async function remove(id: number) {
    await api.deleteTodo(id)
    todos = todos.filter((t) => t.id !== id)
  }

  onMount(load)
</script>

<main class="mx-auto max-w-xl px-4 py-10 sm:py-16">
  <h1 class="text-3xl font-semibold tracking-tight">Daftar Todo</h1>
  <p class="mt-1 min-h-6 text-stone-600">
    {#if status === 'ready' && todos.length > 0}
      {remaining === 0 ? 'Semua sudah selesai' : `${remaining} belum selesai`}
    {/if}
  </p>

  <form class="mt-6 flex gap-2" onsubmit={create}>
    <input
      class="field"
      bind:value={newTitle}
      placeholder="Apa yang perlu dikerjakan?"
      aria-label="Judul todo baru"
    />
    <button
      class="btn btn-primary"
      disabled={creating || status !== 'ready' || !newTitle.trim()}
    >
      Tambah
    </button>
  </form>

  {#if error}
    <div
      class="mt-4 flex items-center justify-between gap-3 rounded-lg border border-red-200 bg-red-50 px-4 py-3 text-sm text-red-800"
      role="alert"
    >
      {error}
      {#if status === 'failed'}
        <button class="btn btn-secondary shrink-0" onclick={load}>Coba lagi</button>
      {/if}
    </div>
  {/if}

  {#if status === 'loading'}
    <p class="mt-10 text-center text-stone-600">Memuat…</p>
  {:else if status === 'ready'}
    <RadioGroup.Root
      bind:value={filter}
      orientation="horizontal"
      aria-label="Filter todo"
      class="mt-6 flex gap-1"
    >
      {#each filters as { value, label } (value)}
        <RadioGroup.Item
          {value}
          class="btn h-9 px-3 text-stone-600 hover:bg-stone-200 data-[state=checked]:bg-stone-800 data-[state=checked]:text-white"
        >
          {label}
        </RadioGroup.Item>
      {/each}
    </RadioGroup.Root>

    {#if visible.length > 0}
      <ul class="mt-3 divide-y divide-stone-200 rounded-xl border border-stone-200 bg-white">
        {#each visible as todo (todo.id)}
          <TodoItem
            {todo}
            onToggle={(completed) => toggle(todo.id, completed)}
            onRename={(title) => update(todo.id, { title })}
            onDelete={() => remove(todo.id)}
          />
        {/each}
      </ul>
    {:else}
      <p class="mt-3 rounded-xl border border-dashed border-stone-300 px-4 py-10 text-center text-stone-600">
        {todos.length === 0
          ? 'Belum ada todo. Tambahkan yang pertama di atas.'
          : 'Tidak ada todo untuk filter ini.'}
      </p>
    {/if}
  {/if}
</main>
