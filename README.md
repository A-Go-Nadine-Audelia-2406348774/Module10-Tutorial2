## Refleksi 2.1 ##

Terminal 1
![alt text](images/image.png)

Terminal 2
![alt text](images/image-1.png)

Terminal 3
![alt text](images/image-2.png)

Terminal 4
![alt text](images/image-3.png)

Saya menjalankan satu terminal untuk server dan tiga terminal untuk client. Setelah koneksi WebSocket berhasil, setiap client menerima pesan sambutan. Ketika saya mengetik teks "tes adpro" di salah satu client atau terminal ke-4, pesan itu dikirim ke server. Server kemudian menggunakan fitur broadcast channel untuk menyebarkan pesan tersebut kembali ke seluruh client secara real-time, sehingga balasan "From server: tes adpro" muncul serentak di ketiga terminal client.

## Refleksi 2.2 ##

Saya memodifikasi port menjadi 8080. Perubahan ini harus dilakukan di dua tempat yaitu pada file server.rs di bagian TcpListener::bind dan pada file client.rs di bagian URI untuk ClientBuilder. Keduanya menggunakan protokol websocket yang sama, yaitu ws:// yang didefinisikan dalam format URI saat client melakukan inisiasi koneksi ke server.

## Refleksi 2.3 ##

Terminal 1
![alt text](images/image-4.png)

Terminal 2
![alt text](images/image-5.png)

Saya menambahkan fitur identitas pengirim dengan memodifikasi file server.rs pada bagian fungsi process. Tujuannya adalah agar setiap pesan yang disebarkan turut menyertakan informasi IP dan port asalnya. Saya menggunakan makro format! di Rust untuk menggabungkan variabel addr milik pengirim dengan variabel text yang berisi pesan asli. Pesan yang telah diformat ulang tersebut kemudian dikirimkan ke dalam channel broadcast menggunakan perintah tx.send. Hasil modifikasi ini membuat ruang obrolan menjadi lebih terstruktur karena setiap client kini dapat mengidentifikasi sumber spesifik dari pesan yang masuk.