# 📖 Ringkasan Belajar Rust & Redis

Dokumen ini adalah ringkasan dari apa yang telah saya pelajari dari file `src/main.rs`, yang berisi contoh penggunaan berbagai fitur Redis dengan Rust menggunakan crate `redis-rs`.

##  Daftar Isi

- [Koneksi 🔌](#koneksi-)
  - [Koneksi Sinkron](#koneksi-sinkron)
  - [Koneksi Asinkron](#koneksi-asinkron)
- [Tipe Data Redis 🧱](#tipe-data-redis-)
  - [String](#string)
  - [List](#list)
  - [Set](#set)
  - [Sorted Set](#sorted-set)
  - [Hash](#hash)
  - [Geo Point](#geo-point)
  - [HyperLogLog](#hyperloglog)
- [Fitur Lanjutan 🚀](#fitur-lanjutan-)
  - [Pipeline](#pipeline)
  - [Transaction](#transaction)
  - [Streams](#streams)
  - [Publish/Subscribe (Pub/Sub)](#publishsubscribe-pubsub)

---

## Koneksi 🔌

Bagian ini menjelaskan cara menghubungkan aplikasi Rust ke server Redis.

### Koneksi Sinkron

Cara paling dasar untuk terhubung ke Redis. Operasi berjalan satu per satu (blocking).

```rust
use redis::{Client, Commands};

let mut client = Client::open("redis://localhost:6379").unwrap();
let _: () = client.set("key", "value").unwrap();
let value: String = client.get("key").unwrap();
```

### Koneksi Asinkron

Menggunakan `async/await` dengan `tokio` untuk operasi non-blocking. Ini lebih efisien untuk aplikasi yang menangani banyak koneksi.

```rust
use redis::{AsyncCommands, Client};

let client = Client::open("redis://localhost:6379")?;
let mut con = client.get_multiplexed_async_connection().await?;
let _: () = con.set("key", "value").await?;
let value: String = con.get("key").await?;
```

---

## Tipe Data Redis 🧱

Redis bukan sekadar database key-value biasa. Ia mendukung berbagai struktur data yang kompleks.

### String

Tipe data paling sederhana. Berguna untuk menyimpan teks atau angka.

| Perintah | Deskripsi |
|---|---|
| `SET` | Menyimpan nilai string. |
| `GET` | Mengambil nilai string. |
| `SETEX` | Menyimpan nilai string dengan waktu kedaluwarsa. |

### List

Kumpulan string yang terurut, mirip seperti array. Berguna untuk antrian (queue) atau tumpukan (stack).

| Perintah | Deskripsi |
|---|---|
| `RPUSH` | Menambahkan elemen ke akhir list. |
| `LPOP` | Mengambil dan menghapus elemen dari awal list. |
| `LLEN` | Mendapatkan panjang list. |
| `LRANGE` | Mengambil elemen dalam rentang tertentu. |

### Set

Kumpulan string yang tidak terurut dan unik. Berguna untuk menyimpan tag atau melacak item unik.

| Perintah | Deskripsi |
|---|---|
| `SADD` | Menambahkan elemen ke set (duplikat diabaikan). |
| `SMEMBERS`| Mengambil semua elemen dari set. |
| `SCARD` | Mendapatkan jumlah elemen dalam set. |
| `SREM` | Menghapus elemen dari set. |

### Sorted Set

Mirip seperti Set, tetapi setiap elemen memiliki skor (score) yang digunakan untuk mengurutkannya.

| Perintah | Deskripsi |
|---|---|
| `ZADD` | Menambahkan elemen dengan skor tertentu. |
| `ZRANGE` | Mengambil elemen yang sudah terurut. |
| `ZCARD` | Mendapatkan jumlah elemen. |
| `ZREM` | Menghapus elemen. |

### Hash

Struktur data untuk menyimpan objek dengan field dan value. Sangat efisien untuk merepresentasikan objek seperti `User` atau `Product`.

| Perintah | Deskripsi |
|---|---|
| `HSET` | Menyimpan satu field dan value dalam hash. |
| `HGETALL` | Mengambil semua field dan value dari sebuah hash. |

### Geo Point

Menyimpan data koordinat (longitude, latitude) dan melakukan query berbasis lokasi.

| Perintah | Deskripsi |
|---|---|
| `GEOADD` | Menambahkan lokasi geografis. |
| `GEODIST` | Menghitung jarak antara dua lokasi. |
| `GEORADIUS`| Mencari lokasi dalam radius tertentu. |

### HyperLogLog

Struktur data probabilistik untuk menghitung jumlah elemen unik dalam sebuah set dengan sangat efisien dari segi memori. Hasilnya adalah perkiraan (estimasi).

| Perintah | Deskripsi |
|---|---|
| `PFADD` | Menambahkan elemen untuk dihitung. |
| `PFCOUNT` | Menghitung perkiraan jumlah elemen unik. |

---

## Fitur Lanjutan 🚀

Fitur-fitur ini membantu mengoptimalkan dan membangun sistem yang lebih kompleks.

### Pipeline

Mengirim beberapa perintah sekaligus ke Redis dalam satu *request*. Ini mengurangi latensi jaringan dan meningkatkan performa.

```rust
redis::pipe()
    .set("key1", "value1")
    .set("key2", "value2")
    .exec_async(&mut con)
    .await?;
```

### Transaction

Memastikan bahwa sekelompok perintah dieksekusi secara atomik (semua berhasil atau tidak sama sekali). Ini penting untuk menjaga konsistensi data.

```rust
redis::pipe()
    .atomic() // <-- Cukup tambahkan ini
    .set("key1", "value1")
    .incr("counter", 1)
    .exec_async(&mut con)
    .await?;
```

### Streams

Struktur data append-only yang kuat untuk membuat sistem messaging atau event streaming. Mendukung *consumer groups* untuk pemrosesan pesan yang terdistribusi.

| Perintah | Deskripsi |
|---|---|
| `XADD` | Menambahkan pesan baru ke stream. |
| `XGROUP CREATE`| Membuat consumer group. |
| `XREADGROUP` | Membaca pesan dari stream sebagai bagian dari group. |

### Publish/Subscribe (Pub/Sub)

Pola messaging di mana *publisher* mengirim pesan ke sebuah *channel*, dan *subscriber* menerima pesan tersebut tanpa mengetahui siapa pengirimnya.

| Perintah | Deskripsi |
|---|---|
| `PUBLISH` | Mengirim pesan ke sebuah channel. |
| `SUBSCRIBE`| Mendengarkan pesan dari satu atau lebih channel. |
