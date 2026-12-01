# FB Rust Lite (Android - Mobile / Tablet / Foldable)

Ứng dụng Facebook siêu nhẹ xây dựng bằng **Rust + Tauri 2.0**, tự động thích ứng giao diện cho điện thoại, máy tính bảng và điện thoại gập.

## Cách tải lên GitHub và tự động xuất file APK

1. Giải nén file `fb-rust-lite.zip`.
2. Vào **GitHub.com**, tạo một kho lưu trữ (Repository) mới tên `fb-rust-lite`.
3. Kéo thả toàn bộ các file và thư mục bên trong `fb-rust-lite` (bao gồm cả thư mục ẩn `.github`) lên kho lưu trữ vừa tạo, sau đó bấm **Commit changes**.
   *Lưu ý:* Nếu kéo thả trên web không nhận thư mục `.github`, bạn có thể tạo thủ công file `.github/workflows/build-apk.yml` trên web GitHub và dán nội dung từ máy tính vào.
4. Vào thẻ **Actions** trên GitHub -> chờ tiến trình **Build Android APK** chạy xong (khoảng 5-8 phút).
5. Bấm vào tiến trình vừa hoàn thành, kéo xuống mục **Artifacts** và tải **FB-Rust-Lite-APK** về để lấy file `.apk`.
