import { svelte } from '@sveltejs/vite-plugin-svelte'
import tailwindcss from '@tailwindcss/vite'
import { defineConfig } from 'vite'

export default defineConfig({
  plugins: [tailwindcss(), svelte()],
  server: {
    // Request API diteruskan ke backend Axum, jadi tidak perlu CORS.
    proxy: {
      '/todos': process.env.API_URL ?? 'http://127.0.0.1:3000',
    },
  },
})
