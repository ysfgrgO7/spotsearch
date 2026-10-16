use std::collections::HashMap;
use std::path::Path;
use std::sync::Mutex;

static ICON_CACHE: Mutex<Option<HashMap<String, Option<String>>>> = Mutex::new(None);

/// Direct Win32 Icon Extraction from .lnk / .exe / files with caching
#[cfg(target_os = "windows")]
pub fn extract_icon_as_data_uri(path: &Path) -> Option<String> {
    let path_str = path.to_string_lossy().to_string();

    // Check cache first
    {
        let mut cache_guard = ICON_CACHE.lock().unwrap();
        let cache = cache_guard.get_or_insert_with(HashMap::new);
        if let Some(cached) = cache.get(&path_str) {
            return cached.clone();
        }
    }

    let result = extract_icon_as_data_uri_impl(path);

    // Save into cache
    {
        let mut cache_guard = ICON_CACHE.lock().unwrap();
        let cache = cache_guard.get_or_insert_with(HashMap::new);
        cache.insert(path_str, result.clone());
    }

    result
}

#[cfg(target_os = "windows")]
fn extract_icon_as_data_uri_impl(path: &Path) -> Option<String> {
    use base64::Engine;
    use std::os::windows::ffi::OsStrExt;
    use windows::core::PCWSTR;
    use windows::Win32::Graphics::Gdi::{
        CreateCompatibleDC, DeleteDC, DeleteObject, GetDIBits, GetObjectW, BITMAP, BITMAPINFO,
        BITMAPINFOHEADER, BI_RGB, DIB_RGB_COLORS, HDC,
    };
    use windows::Win32::Storage::FileSystem::FILE_FLAGS_AND_ATTRIBUTES;
    use windows::Win32::UI::Shell::{SHGetFileInfoW, SHFILEINFOW, SHGFI_ICON, SHGFI_LARGEICON};
    use windows::Win32::UI::WindowsAndMessaging::{DestroyIcon, GetIconInfo, ICONINFO};

    let wide: Vec<u16> = path.as_os_str().encode_wide().chain(Some(0)).collect();
    let mut shfi = SHFILEINFOW::default();
    let res = unsafe {
        SHGetFileInfoW(
            PCWSTR(wide.as_ptr()),
            FILE_FLAGS_AND_ATTRIBUTES(0),
            Some(&mut shfi as *mut _ as *mut _),
            std::mem::size_of::<SHFILEINFOW>() as u32,
            SHGFI_ICON | SHGFI_LARGEICON,
        )
    };

    if res == 0 || shfi.hIcon.is_invalid() {
        return None;
    }

    let hicon = shfi.hIcon;
    let mut icon_info = ICONINFO::default();
    let got_info = unsafe { GetIconInfo(hicon, &mut icon_info) };

    if got_info.is_err() {
        unsafe {
            let _ = DestroyIcon(hicon);
        }
        return None;
    }

    let hbm_color = icon_info.hbmColor;
    let hbm_mask = icon_info.hbmMask;

    if hbm_color.is_invalid() {
        unsafe {
            if !hbm_mask.is_invalid() {
                let _ = DeleteObject(hbm_mask);
            }
            let _ = DestroyIcon(hicon);
        }
        return None;
    }

    let mut bmp = BITMAP::default();
    let got_obj = unsafe {
        GetObjectW(
            hbm_color,
            std::mem::size_of::<BITMAP>() as i32,
            Some(&mut bmp as *mut _ as *mut _),
        )
    };

    if got_obj == 0 {
        unsafe {
            let _ = DeleteObject(hbm_color);
            if !hbm_mask.is_invalid() {
                let _ = DeleteObject(hbm_mask);
            }
            let _ = DestroyIcon(hicon);
        }
        return None;
    }

    let width = bmp.bmWidth;
    let height = bmp.bmHeight;
    let abs_height = height.abs();

    if width <= 0 || abs_height <= 0 {
        unsafe {
            let _ = DeleteObject(hbm_color);
            if !hbm_mask.is_invalid() {
                let _ = DeleteObject(hbm_mask);
            }
            let _ = DestroyIcon(hicon);
        }
        return None;
    }

    let mut bmi = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: width,
            biHeight: -abs_height, // negative for top-down DIB
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB.0,
            ..Default::default()
        },
        ..Default::default()
    };

    let pixel_count = (width * abs_height) as usize;
    let mut bgra_buf = vec![0u8; pixel_count * 4];

    unsafe {
        let hdc = CreateCompatibleDC(HDC::default());
        let _ = GetDIBits(
            hdc,
            hbm_color,
            0,
            abs_height as u32,
            Some(bgra_buf.as_mut_ptr() as *mut _),
            &mut bmi,
            DIB_RGB_COLORS,
        );
        let _ = DeleteDC(hdc);
        let _ = DeleteObject(hbm_color);
        if !hbm_mask.is_invalid() {
            let _ = DeleteObject(hbm_mask);
        }
        let _ = DestroyIcon(hicon);
    }

    // Check if alpha channel has non-zero values; if completely 0 (legacy 24-bit RGB icons in 32-bit container), set alpha to 255
    let has_alpha = bgra_buf.chunks_exact(4).any(|p| p[3] > 0);
    if !has_alpha {
        for pixel in bgra_buf.chunks_exact_mut(4) {
            pixel[3] = 255;
        }
    }

    // Create 32-bit uncompressed BMP file in memory
    // BITMAPFILEHEADER (14 bytes) + BITMAPINFOHEADER (40 bytes) + pixel data
    let file_header_size = 14u32;
    let info_header_size = 40u32;
    let image_size = (pixel_count * 4) as u32;
    let file_size = file_header_size + info_header_size + image_size;
    let data_offset = file_header_size + info_header_size;

    let mut bmp_data = Vec::with_capacity(file_size as usize);
    // BITMAPFILEHEADER
    bmp_data.extend_from_slice(b"BM");
    bmp_data.extend_from_slice(&file_size.to_le_bytes());
    bmp_data.extend_from_slice(&0u32.to_le_bytes()); // Reserved (4 bytes)
    bmp_data.extend_from_slice(&data_offset.to_le_bytes());

    // BITMAPINFOHEADER (top-down DIB)
    bmp_data.extend_from_slice(&info_header_size.to_le_bytes());
    bmp_data.extend_from_slice(&width.to_le_bytes());
    bmp_data.extend_from_slice(&(-abs_height).to_le_bytes());
    bmp_data.extend_from_slice(&1u16.to_le_bytes()); // Planes
    bmp_data.extend_from_slice(&32u16.to_le_bytes()); // BitCount
    bmp_data.extend_from_slice(&0u32.to_le_bytes()); // BI_RGB
    bmp_data.extend_from_slice(&image_size.to_le_bytes());
    bmp_data.extend_from_slice(&0u32.to_le_bytes()); // XPelsPerMeter
    bmp_data.extend_from_slice(&0u32.to_le_bytes()); // YPelsPerMeter
    bmp_data.extend_from_slice(&0u32.to_le_bytes()); // ClrUsed
    bmp_data.extend_from_slice(&0u32.to_le_bytes()); // ClrImportant

    bmp_data.extend_from_slice(&bgra_buf);

    let b64 = base64::engine::general_purpose::STANDARD.encode(&bmp_data);
    Some(format!("data:image/bmp;base64,{}", b64))
}

#[cfg(not(target_os = "windows"))]
#[allow(dead_code)]
pub fn extract_icon_as_data_uri(_path: &Path) -> Option<String> {
    None
}
