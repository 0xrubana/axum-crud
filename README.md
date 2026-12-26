# axum-crud

Aplikasi daftar todo sederhana: REST API dengan Rust dan Axum, data disimpan di SQLite, dan antarmuka web dengan Svelte.

## Teknologi

- **Backend:** Rust (edition 2024), Axum 0.8, SQLx 0.9, SQLite
- **Frontend:** Svelte 5, Tailwind CSS 4, Bits UI, Vite 6

## Menjalankan

Kebutuhan: [Rust](https://rustup.rs) dan [Node.js](https://nodejs.org) beserta npm. Di Windows, Rust juga memerlukan C++ Build Tools.

Jalankan backend dari folder utama proyek:

```sh
cargo run
```

API berjalan di `http://127.0.0.1:3000`. File `todos.db` dibuat otomatis saat pertama kali dijalankan.

Lalu jalankan frontend di terminal kedua:

```sh
cd frontend
npm install
npm run dev
```

Buka `http://localhost:5173`. Server Vite meneruskan request `/todos` ke backend.

## Konfigurasi

Semua environment variable ini opsional.

| Variabel | Dipakai oleh | Nilai bawaan |
|---|---|---|
| `DATABASE_URL` | Backend | `sqlite://todos.db` |
| `ADDR` | Backend | `127.0.0.1:3000` |
| `API_URL` | Server dev frontend | `http://127.0.0.1:3000` |

## API

| Method | Path | Fungsi | Status berhasil |
|---|---|---|---|
| `GET` | `/todos` | Daftar semua todo | 200 |
| `POST` | `/todos` | Buat todo | 201 |
| `GET` | `/todos/{id}` | Ambil satu todo | 200 |
| `PATCH` | `/todos/{id}` | Ubah `title` dan/atau `completed` | 200 |
| `DELETE` | `/todos/{id}` | Hapus todo | 204 |

Contoh body untuk membuat todo:

```json
{ "title": "Belajar Axum" }
```

Contoh respons:

```json
{ "id": 1, "title": "Belajar Axum", "completed": false }
```

Pada `PATCH`, field yang tidak dikirim tidak berubah. Todo yang tidak ada menghasilkan 404, dan judul kosong menghasilkan 422, dengan body seperti ini:

```json
{ "error": "todo tidak ditemukan" }
```

File [`requests.http`](requests.http) berisi contoh semua request, yang bisa dikirim dari VS Code dengan ekstensi REST Client.

## Struktur

```text
src/main.rs     Konfigurasi, koneksi database, dan server
src/todo.rs     Tabel, route, dan handler todo
src/error.rs    Error dan respons JSON-nya
frontend/       Antarmuka web Svelte
requests.http   Contoh request API
```

## Pengembangan

```sh
cargo fmt
cargo clippy
```

Di folder `frontend`:

```sh
npm run check
npm run build
```

Hasil build frontend ada di `frontend/dist`. Backend belum menyajikan file ini, jadi untuk produksi diperlukan server web yang menyajikannya dan meneruskan `/todos` ke backend.
