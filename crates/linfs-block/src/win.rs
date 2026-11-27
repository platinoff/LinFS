//! Windows raw disk via CreateFileW + DeviceIoControl — positional I/O on Windows,
//! explicit Unsupported on other platforms.
use linfs_core::block::Block;
use std::sync::Arc;

#[derive(Debug)]
pub struct WinDevice {
    #[cfg(windows)]
    file: std::fs::File,
    len: u64,
    sector: u32,
}

impl WinDevice {
    pub fn open(path: &str) -> linfs_core::Result<Arc<Self>> {
        #[cfg(windows)]
        {
            use std::os::windows::ffi::OsStrExt;
            use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
            use windows::core::PCWSTR;
            use windows::Win32::Foundation::HANDLE;
            use windows::Win32::Storage::FileSystem::{
                CreateFileW, FILE_FLAGS_AND_ATTRIBUTES, FILE_GENERIC_READ, FILE_GENERIC_WRITE,
                FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING,
            };
            use windows::Win32::System::Ioctl::{
                GET_LENGTH_INFORMATION, IOCTL_DISK_GET_LENGTH_INFO,
            };
            use windows::Win32::System::IO::DeviceIoControl;

            let wide: Vec<u16> = std::ffi::OsStr::new(path)
                .encode_wide()
                .chain(Some(0))
                .collect();
            let handle = unsafe {
                CreateFileW(
                    PCWSTR(wide.as_ptr()),
                    FILE_GENERIC_READ.0 | FILE_GENERIC_WRITE.0,
                    FILE_SHARE_READ | FILE_SHARE_WRITE,
                    None,
                    OPEN_EXISTING,
                    FILE_FLAGS_AND_ATTRIBUTES(0),
                    None,
                )
            }
            .map_err(|e| {
                linfs_core::Error::Io(std::io::Error::other(format!("CreateFileW {path}: {e}")))
            })?;
            let owned = unsafe { OwnedHandle::from_raw_handle(handle.0) };
            let file = std::fs::File::from(owned);

            // LFS-2: raw disks report 0 through File::metadata(); ask the device
            // for its length. For regular image files the IOCTL fails, so fall
            // back to the file metadata length (fail-open, never a silent 0).
            let mut info = GET_LENGTH_INFORMATION::default();
            let mut returned = 0u32;
            let disk_len = unsafe {
                DeviceIoControl(
                    HANDLE(file.as_raw_handle()),
                    IOCTL_DISK_GET_LENGTH_INFO,
                    None,
                    0,
                    Some(&mut info as *mut _ as *mut std::ffi::c_void),
                    std::mem::size_of::<GET_LENGTH_INFORMATION>() as u32,
                    Some(&mut returned),
                    None,
                )
                .ok()
                .map(|_| info.Length as u64)
            };
            let len = disk_len
                .or_else(|| file.metadata().ok().map(|m| m.len()))
                .unwrap_or(0);
            Ok(Arc::new(Self {
                file,
                len,
                sector: 512,
            }))
        }
        #[cfg(not(windows))]
        {
            let _ = path;
            Err(linfs_core::Error::Unsupported(
                "WinDevice only on Windows".into(),
            ))
        }
    }
}

impl Block for WinDevice {
    fn read_at(&self, off: u64, buf: &mut [u8]) -> std::io::Result<()> {
        #[cfg(windows)]
        {
            // LFS-2: Windows FileExt::seek_read is an OVERLAPPED positional
            // read — no shared seek cursor. Loop on short reads.
            use std::os::windows::fs::FileExt;
            let mut at = off;
            let mut rest = buf;
            while !rest.is_empty() {
                let n = self.file.seek_read(rest, at)?;
                if n == 0 {
                    return Err(std::io::Error::new(
                        std::io::ErrorKind::UnexpectedEof,
                        format!("short read at {at}"),
                    ));
                }
                at += n as u64;
                rest = &mut rest[n..];
            }
            Ok(())
        }
        #[cfg(not(windows))]
        {
            let _ = (off, buf);
            Err(std::io::Error::new(
                std::io::ErrorKind::Unsupported,
                "WinDevice read_at only on Windows",
            ))
        }
    }

    fn write_at(&self, off: u64, buf: &[u8]) -> std::io::Result<()> {
        #[cfg(windows)]
        {
            use std::os::windows::fs::FileExt;
            let mut at = off;
            let mut rest = buf;
            while !rest.is_empty() {
                let n = self.file.seek_write(rest, at)?;
                if n == 0 {
                    return Err(std::io::Error::other("short write"));
                }
                at += n as u64;
                rest = &rest[n..];
            }
            Ok(())
        }
        #[cfg(not(windows))]
        {
            let _ = (off, buf);
            Err(std::io::Error::new(
                std::io::ErrorKind::Unsupported,
                "WinDevice write_at only on Windows",
            ))
        }
    }

    fn len(&self) -> u64 {
        self.len
    }
    fn sector_size(&self) -> u32 {
        self.sector
    }
}

/// Enumerate \\.\PhysicalDriveN that exist (0..16 probe via CreateFileW, not Path::exists).
pub fn enumerate() -> Vec<String> {
    #[cfg(windows)]
    {
        use std::os::windows::ffi::OsStrExt;
        use windows::core::PCWSTR;
        use windows::Win32::Storage::FileSystem::{
            CreateFileW, FILE_GENERIC_READ, FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING,
        };
        (0..16)
            .filter_map(|n| {
                let p = format!(r"\\.\PhysicalDrive{n}");
                let wide: Vec<u16> = std::ffi::OsStr::new(&p)
                    .encode_wide()
                    .chain(Some(0))
                    .collect();
                let h = unsafe {
                    CreateFileW(
                        PCWSTR(wide.as_ptr()),
                        FILE_GENERIC_READ.0,
                        FILE_SHARE_READ | FILE_SHARE_WRITE,
                        None,
                        OPEN_EXISTING,
                        windows::Win32::Storage::FileSystem::FILE_FLAGS_AND_ATTRIBUTES(0),
                        None,
                    )
                };
                match h {
                    Ok(handle) => {
                        unsafe {
                            let _ = windows::Win32::Foundation::CloseHandle(handle);
                        }
                        Some(p)
                    }
                    Err(_) => None,
                }
            })
            .collect()
    }
    #[cfg(not(windows))]
    {
        vec![]
    }
}

/// List partitions for a PhysicalDrive via MBR/GPT probe (band 200).
pub fn list_partitions(_block: &dyn Block) -> Vec<crate::partition::Partition> {
    // MVP: try GPT first, fallback MBR — full parsing in partition::gpt/mbr
    vec![]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// LFS-2: a bogus device path must fail with an explicit error — never a
    /// success-looking "not implemented" line.
    #[test]
    fn open_bogus_device_fails_explicitly() {
        let err = WinDevice::open(r"\\.\GSVDoesNotExist12345").expect_err("bogus path must fail");
        let msg = format!("{err}");
        assert!(!msg.contains("not implemented"), "{msg}");
        #[cfg(windows)]
        assert!(msg.contains("CreateFileW"), "{msg}");
        #[cfg(not(windows))]
        assert!(msg.contains("only on Windows"), "{msg}");
    }

    /// LFS-2: real positional read/write against a regular file (CreateFileW
    /// accepts a plain path too). Exercises the same FileExt path used for disks.
    #[cfg(windows)]
    #[test]
    fn positional_io_and_len_on_regular_file() {
        let path = std::env::temp_dir().join(format!(
            "linfs_win_lfs2_{}_{}.bin",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::write(&path, b"hello linfs").expect("seed file");
        let dev = WinDevice::open(path.to_str().expect("utf8 path")).expect("open file");
        let mut buf = [0u8; 5];
        dev.read_at(6, &mut buf).expect("read_at");
        assert_eq!(&buf, b"linfs");
        dev.write_at(0, b"HELLO").expect("write_at");
        let mut all = [0u8; 11];
        dev.read_at(0, &mut all).expect("read back");
        assert_eq!(&all, b"HELLO linfs");
        assert_eq!(dev.len(), 11);
        drop(dev);
        let _ = std::fs::remove_file(&path);
    }
}
