# Frontend Todo

Svelte 5, Tailwind CSS 4, dan Bits UI (komponen headless), dibangun dengan Vite.

```sh
npm install
npm run dev     # http://localhost:5173
npm run check   # pemeriksaan tipe
npm run build   # hasil di dist/
```

Backend Axum harus berjalan. Server dev meneruskan `/todos` ke `http://127.0.0.1:3000`;
gunakan environment variable `API_URL` jika alamat backend berbeda.
