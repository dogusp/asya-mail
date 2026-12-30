//! Where Windows looks for the libraries (DLLs) this program loads by name: beside the program, in Windows' own folder,
//! and nowhere else. Otherwise the folder Asya Mail was started in and those in `PATH` count too, and a file of the right
//! name there runs as Asya Mail.
#![allow(unsafe_code)] // Plain calls of Windows.

use std::io;
use std::path::PathBuf;

use windows::Win32::Foundation::HMODULE;
use windows::Win32::System::Diagnostics::Debug::{
    GetErrorMode, SEM_FAILCRITICALERRORS, SetErrorMode, THREAD_ERROR_MODE,
};
use windows::Win32::System::LibraryLoader::{
    AddDllDirectory, GetModuleFileNameW, GetModuleHandleW, LOAD_LIBRARY_SEARCH_DEFAULT_DIRS,
    SetDefaultDllDirectories,
};
use windows::core::{HSTRING, w};

/// The longest path Windows has, in characters.
const LONGEST: usize = 32_768;

/// Call it first thing. It holds for this process alone, not for those it starts
/// (<https://learn.microsoft.com/en-us/windows/win32/api/libloaderapi/nf-libloaderapi-setdefaultdlldirectories>).
///
/// Qt was loaded before anything of ours ran. Where it is somewhere else than the program, as in a build of one's own, the
/// rest of it is looked for there too.
///
/// # Errors
///
/// Windows' own; then libraries are found as before.
pub fn only_ours_and_the_systems() -> io::Result<()> {
    // SAFETY: a plain call.
    unsafe { SetDefaultDllDirectories(LOAD_LIBRARY_SEARCH_DEFAULT_DIRS) }?;
    // SAFETY: the name ends with a zero. A module that is linked in stays as long as the process.
    let Ok(qt) = (unsafe { GetModuleHandleW(w!("Qt6Core.dll")) }) else {
        return Ok(());
    };
    let place = path_of(Some(qt))?;
    if let Some(folder) = place.parent()
        && path_of(None)?.parent() != Some(folder)
    {
        // SAFETY: the path ends with a zero and outlives the call.
        if unsafe { AddDllDirectory(&HSTRING::from(folder)) }.is_null() {
            return Err(io::Error::last_os_error());
        }
    }
    Ok(())
}

/// Has a program that can't start fail, in place of a box of Windows' own that waits for the user: "The code execution cannot proceed
/// because …". What Asya Mail starts takes this over, so a helper that can't start is an error Asya Mail tells of itself. Microsoft
/// advises it to every program
/// (<https://learn.microsoft.com/en-us/windows/win32/api/errhandlingapi/nf-errhandlingapi-seterrormode>).
pub fn errors_are_told_by_us() {
    // SAFETY: plain calls. Nobody else changes it between the two: this runs first thing.
    unsafe { SetErrorMode(THREAD_ERROR_MODE(GetErrorMode()) | SEM_FAILCRITICALERRORS) };
}

/// The file a module was loaded from; the program without one.
fn path_of(module: Option<HMODULE>) -> io::Result<PathBuf> {
    let mut path = vec![0; LONGEST];
    // SAFETY: Windows writes at most as much as there is room for.
    let length = unsafe { GetModuleFileNameW(module, &mut path) };
    match usize::try_from(length) {
        Ok(length) if length > 0 && length < LONGEST => {
            Ok(HSTRING::from_wide(&path[..length]).to_os_string().into())
        }
        _ => Err(io::Error::last_os_error()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::System::LibraryLoader::LoadLibraryW;

    #[test]
    fn windows_asks_nothing_when_a_program_cannot_start() {
        errors_are_told_by_us();
        // SAFETY: a plain call.
        let mode = unsafe { GetErrorMode() };
        assert_ne!(mode & SEM_FAILCRITICALERRORS.0, 0);
    }

    // One test: it changes the whole process.
    #[test]
    fn a_library_in_the_current_folder_is_not_found_and_windows_own_are() {
        let place = tempfile::tempdir().unwrap();
        let system = PathBuf::from(std::env::var_os("SystemRoot").unwrap()).join("System32");
        let name = "asya-mail-not-here.dll";
        std::fs::copy(system.join("version.dll"), place.path().join(name)).unwrap();
        std::env::set_current_dir(place.path()).unwrap();
        // SAFETY: a library of Windows itself, under another name.
        let load = |name: &str| unsafe { LoadLibraryW(&HSTRING::from(name)) };
        assert!(load(name).is_ok(), "Windows finds it there by itself");
        only_ours_and_the_systems().unwrap();
        let other = "asya-mail-nor-here.dll";
        std::fs::copy(system.join("version.dll"), place.path().join(other)).unwrap();
        assert!(load(other).is_err());
        assert!(load("version.dll").is_ok());
        std::env::set_current_dir(system).unwrap();
        assert!(path_of(None).unwrap().is_file());
    }
}
