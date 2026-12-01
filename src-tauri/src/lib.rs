use tauri::{WebviewUrl, WebviewWindowBuilder};

const ADAPTIVE_SCRIPT: &str = r#"
(function() {
  // Ngưỡng 720px: dưới 720px là Mobile, từ 720px trở lên là Tablet hoặc Máy gập mở rộng
  const TABLET_BREAKPOINT = 720;

  function applyAdaptiveLayout() {
    const isLargeScreen = window.innerWidth >= TABLET_BREAKPOINT;
    const host = window.location.hostname;

    // Tự động chuyển đổi giữa bản Mobile và bản Desktop/Tablet khi gập hoặc xoay màn hình
    if (isLargeScreen && host === 'm.facebook.com') {
      window.location.replace(window.location.href.replace('m.facebook.com', 'www.facebook.com'));
    } else if (!isLargeScreen && host === 'www.facebook.com') {
      window.location.replace(window.location.href.replace('www.facebook.com', 'm.facebook.com'));
    }
  }

  // Tối ưu tốc độ cuộn và ẩn các thanh nhắc tải app gốc
  const style = document.createElement('style');
  style.innerHTML = `
    * { -webkit-tap-highlight-color: transparent; }
    [data-sigil="m-promo-banner"], #MChromeHeader [data-sigil="install-app-banner"] {
      display: none !important;
    }
  `;
  document.addEventListener('DOMContentLoaded', () => {
    document.head.appendChild(style);
    applyAdaptiveLayout();
  });

  // Lắng nghe sự kiện gập/mở máy hoặc xoay ngang màn hình
  let resizeTimer;
  window.addEventListener('resize', () => {
    clearTimeout(resizeTimer);
    resizeTimer = setTimeout(applyAdaptiveLayout, 400);
  });
})();
"#;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let url = WebviewUrl::External("https://m.facebook.com".parse().unwrap());

            WebviewWindowBuilder::new(app, "main", url)
                .initialization_script(ADAPTIVE_SCRIPT)
                .build()?;

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("Lỗi khi khởi chạy ứng dụng FB Rust Lite");
}
