export interface Todo {
  id: number
  title: string
  completed: boolean
}

async function request<T>(path: string, method = 'GET', body?: unknown): Promise<T> {
  let res: Response
  try {
    res = await fetch(path, {
      method,
      headers: body === undefined ? undefined : { 'Content-Type': 'application/json' },
      body: body === undefined ? undefined : JSON.stringify(body),
    })
  } catch {
    throw new Error('Tidak dapat terhubung ke server.')
  }

  if (!res.ok) {
    // Error dari backend berbentuk { "error": "..." }, tetapi proxy atau Axum bisa membalas teks biasa.
    const data = await res.json().catch(() => null)
    throw new Error(data?.error ?? `Permintaan gagal (${res.status}). Pastikan backend berjalan.`)
  }
  return res.status === 204 ? (undefined as T) : res.json()
}

export const listTodos = () => request<Todo[]>('/todos')

export const createTodo = (title: string) => request<Todo>('/todos', 'POST', { title })

export const updateTodo = (id: number, changes: Partial<Omit<Todo, 'id'>>) =>
  request<Todo>(`/todos/${id}`, 'PATCH', changes)

export const deleteTodo = (id: number) => request<void>(`/todos/${id}`, 'DELETE')
