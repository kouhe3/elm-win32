use std::ffi::OsString;
use std::os::windows::ffi::OsStringExt;
use std::path::PathBuf;
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::Controls::Dialogs::*;
use windows::core::{HSTRING, PCWSTR, PWSTR};

pub(crate) fn encode_filters(filters: &[(&str, &str)]) -> Vec<u16> {
    let mut encoded = Vec::new();
    for &(label, pattern) in filters {
        for field in [label, pattern] {
            assert!(
                !field.is_empty() && !field.contains('\0'),
                "invalid file filter"
            );
            encoded.extend(field.encode_utf16());
            encoded.push(0);
        }
    }
    encoded.push(0);
    encoded
}

pub(crate) fn open_file(owner: HWND, title: &str, filters: &[u16]) -> Result<Option<PathBuf>, u32> {
    select_file(
        owner,
        title,
        filters,
        &mut vec![0; 32_768],
        PCWSTR::null(),
        false,
    )
}

pub(crate) fn save_file(owner: HWND, title: &str, filters: &[u16]) -> Result<Option<PathBuf>, u32> {
    select_file(
        owner,
        title,
        filters,
        &mut vec![0; 32_768],
        PCWSTR::null(),
        true,
    )
}

fn select_file(
    owner: HWND,
    title: &str,
    filters: &[u16],
    path: &mut [u16],
    directory: PCWSTR,
    save: bool,
) -> Result<Option<PathBuf>, u32> {
    let title = HSTRING::from(title);
    let mut dialog = OPENFILENAMEW {
        lStructSize: size_of::<OPENFILENAMEW>() as u32,
        hwndOwner: owner,
        lpstrFilter: if filters.len() == 1 {
            PCWSTR::null()
        } else {
            PCWSTR(filters.as_ptr())
        },
        nFilterIndex: 1,
        lpstrFile: PWSTR(path.as_mut_ptr()),
        nMaxFile: path.len() as u32,
        lpstrInitialDir: directory,
        lpstrTitle: PCWSTR(title.as_ptr()),
        Flags: OFN_EXPLORER
            | OFN_NOCHANGEDIR
            | if save {
                OFN_PATHMUSTEXIST | OFN_OVERWRITEPROMPT
            } else {
                OFN_FILEMUSTEXIST
            },
        ..Default::default()
    };
    let selected = unsafe {
        if save {
            GetSaveFileNameW(&mut dialog)
        } else {
            GetOpenFileNameW(&mut dialog)
        }
    };
    if selected.as_bool() {
        let end = path
            .iter()
            .position(|&unit| unit == 0)
            .expect("file path terminator");
        return Ok(Some(OsString::from_wide(&path[..end]).into()));
    }
    match unsafe { CommDlgExtendedError() }.0 {
        0 => Ok(None),
        code => Err(code),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;
    use std::os::windows::ffi::OsStrExt;
    use std::time::{Duration, Instant};
    use windows::Win32::Foundation::{LPARAM, WPARAM};
    use windows::Win32::UI::WindowsAndMessaging::*;
    use windows::core::w;

    #[derive(Clone, Copy)]
    struct PickerAction<'a> {
        title: &'a str,
        accept: bool,
        deadline: Instant,
    }

    thread_local! {
        static ACTION: Cell<Option<PickerAction<'static>>> = const { Cell::new(None) };
    }

    unsafe extern "system" fn drive_picker(_: HWND, _: u32, _: usize, _: u32) {
        let Some(action) = ACTION.get() else {
            return;
        };
        let Ok(dialog) = (unsafe { FindWindowW(w!("#32770"), &HSTRING::from(action.title)) })
        else {
            return;
        };
        unsafe {
            if !action.accept || Instant::now() >= action.deadline {
                let _ = PostMessageW(Some(dialog), WM_CLOSE, WPARAM(0), LPARAM(0));
            } else if let Ok(button) = GetDlgItem(Some(dialog), IDOK.0) {
                // BM_CLICK can be ignored when the picker is not active.
                let _ = PostMessageW(
                    Some(dialog),
                    WM_COMMAND,
                    WPARAM(IDOK.0 as usize),
                    LPARAM(button.0 as isize),
                );
            }
        }
    }

    fn drive<T>(title: &'static str, accept: bool, show: impl FnOnce() -> T) -> T {
        ACTION.set(Some(PickerAction {
            title,
            accept,
            deadline: Instant::now() + Duration::from_secs(5),
        }));
        let timer = unsafe { SetTimer(None, 0, 250, Some(drive_picker)) };
        assert_ne!(timer, 0);
        let result = show();
        unsafe { KillTimer(None, timer) }.unwrap();
        ACTION.set(None);
        result
    }

    #[test]
    #[ignore = "opens native file dialogs; run in an interactive Windows session"]
    fn native_file_picker_selects_unicode_path_and_cancels_for_open_and_save() {
        const OPEN: &str = "elm-win32 open picker regression";
        const SAVE: &str = "elm-win32 save picker regression";
        let directory =
            std::env::temp_dir().join(format!("elm-win32-picker-{}", std::process::id()));
        std::fs::create_dir(&directory).unwrap();
        let existing = directory.join("选择.txt");
        let destination = directory.join("保存.txt");
        std::fs::write(&existing, "original").unwrap();
        let initial_dir: Vec<_> = directory.as_os_str().encode_wide().chain([0]).collect();
        let filters = encode_filters(&[("文本", "*.txt;*.log"), ("All", "*.*")]);
        let select = |title, path: &std::path::Path, save| {
            let mut buffer = vec![0; 32_768];
            for (out, unit) in buffer
                .iter_mut()
                .zip(path.file_name().unwrap().encode_wide())
            {
                *out = unit;
            }
            drive(title, true, || {
                select_file(
                    HWND::default(),
                    title,
                    &filters,
                    &mut buffer,
                    PCWSTR(initial_dir.as_ptr()),
                    save,
                )
            })
        };
        let opened = select(OPEN, &existing, false);
        let saved = select(SAVE, &destination, true);
        let destination_created = destination.exists();
        let original = std::fs::read_to_string(&existing).unwrap();
        std::fs::remove_file(&existing).unwrap();
        if destination_created {
            std::fs::remove_file(&destination).unwrap();
        }
        std::fs::remove_dir(&directory).unwrap();
        assert_eq!(opened, Ok(Some(existing)));
        assert_eq!(saved, Ok(Some(destination)));
        assert_eq!(original, "original");
        assert!(!destination_created);
        assert_eq!(
            drive(OPEN, false, || open_file(HWND::default(), OPEN, &filters)),
            Ok(None)
        );
        assert_eq!(
            drive(SAVE, false, || save_file(HWND::default(), SAVE, &filters)),
            Ok(None)
        );
    }
}
