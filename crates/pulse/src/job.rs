use crate::{Report, Result};
use std::{
    hash::{DefaultHasher, Hash, Hasher},
    io,
    mem::size_of,
    os::windows::{io::AsRawHandle, process::CommandExt},
    process::Command,
    ptr::{null, null_mut},
    time::{Duration, Instant},
};
use velltick_engine::native::times;
use windows_sys::Win32::{
    Foundation::*,
    System::{Diagnostics::ToolHelp::*, JobObjects::*, Threading::*},
};
struct Handle(HANDLE);
impl Drop for Handle {
    fn drop(&mut self) {
        // SAFETY: handles enter this type only after a successful Win32 call.
        unsafe {
            CloseHandle(self.0);
        }
    }
}
fn thread(pid: u32) -> Result<Handle> {
    // SAFETY: snapshot lives through enumeration. The workload is still suspended.
    unsafe {
        let snapshot = CreateToolhelp32Snapshot(TH32CS_SNAPTHREAD, 0);
        if snapshot == INVALID_HANDLE_VALUE {
            return Err(io::Error::last_os_error().into());
        }
        let owner = Handle(snapshot);
        let mut entry = THREADENTRY32 {
            dwSize: size_of::<THREADENTRY32>() as u32,
            ..Default::default()
        };
        let mut ok = Thread32First(owner.0, &mut entry);
        while ok != 0 {
            if entry.th32OwnerProcessID == pid {
                let h = OpenThread(THREAD_SUSPEND_RESUME, 0, entry.th32ThreadID);
                if !h.is_null() {
                    return Ok(Handle(h));
                }
                break;
            }
            ok = Thread32Next(owner.0, &mut entry)
        }
        Err(io::Error::last_os_error().into())
    }
}
pub fn run(cmd: &[String]) -> Result<Report> {
    // SAFETY: the unnamed job handle is local, non-inheritable and used until final accounting.
    let job = unsafe { CreateJobObjectW(null(), null()) };
    if job.is_null() {
        return Err(io::Error::last_os_error().into());
    }
    let job = Handle(job);
    let program = if cmd[0] == "npm" { "npm.cmd" } else { &cmd[0] };
    let mut child = Command::new(program)
        .args(&cmd[1..])
        .creation_flags(CREATE_SUSPENDED)
        .spawn()?;
    let start = Instant::now();
    let before = times();
    let begin = (|| -> Result<()> {
        let t = thread(child.id())?;
        // SAFETY: assign before resuming, so even the first descendant is accounted for.
        unsafe {
            if AssignProcessToJobObject(job.0, child.as_raw_handle()) == 0
                || ResumeThread(t.0) == u32::MAX
            {
                return Err(io::Error::last_os_error().into());
            }
        }
        Ok(())
    })();
    if let Err(e) = begin {
        let _ = child.kill();
        let _ = child.wait();
        return Err(e);
    }
    let exit = child.wait()?.code().unwrap_or(-1);
    let mut a = JOBOBJECT_BASIC_AND_IO_ACCOUNTING_INFORMATION::default();
    let mut limits = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
    // SAFETY: each information class is paired with its exact output type and size.
    unsafe {
        loop {
            if QueryInformationJobObject(
                job.0,
                JobObjectBasicAndIoAccountingInformation,
                (&mut a as *mut JOBOBJECT_BASIC_AND_IO_ACCOUNTING_INFORMATION).cast(),
                size_of_val(&a) as u32,
                null_mut(),
            ) == 0
            {
                return Err(io::Error::last_os_error().into());
            }
            if a.BasicInfo.ActiveProcesses == 0 {
                break;
            }
            std::thread::sleep(Duration::from_millis(20))
        }
        if QueryInformationJobObject(
            job.0,
            JobObjectExtendedLimitInformation,
            (&mut limits as *mut JOBOBJECT_EXTENDED_LIMIT_INFORMATION).cast(),
            size_of_val(&limits) as u32,
            null_mut(),
        ) == 0
        {
            return Err(io::Error::last_os_error().into());
        }
    }
    let mut hash = DefaultHasher::new();
    cmd.hash(&mut hash);
    std::env::current_dir()?.hash(&mut hash);
    let cpu_ms = ((a.BasicInfo.TotalKernelTime + a.BasicInfo.TotalUserTime) / 10000) as u64;
    Ok(Report {
        program: std::path::Path::new(program)
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned(),
        workload: format!("{:016x}", hash.finish()),
        cores: std::thread::available_parallelism()?.get(),
        wall_ms: start.elapsed().as_millis() as u64,
        cpu_ms,
        peak_commit: limits.PeakJobMemoryUsed as u64,
        read: a.IoInfo.ReadTransferCount,
        written: a.IoInfo.WriteTransferCount,
        processes: a.BasicInfo.TotalProcesses,
        background_cpu_ms: before.zip(times()).map(|((i, t), (ii, tt))| {
            ((tt - t).saturating_sub(ii - i) / 10000).saturating_sub(cpu_ms)
        }),
        exit,
    })
}

#[test]
fn accounts_for_short_lived_child() {
    let cmd = ["cmd.exe", "/d", "/c", "hostname.exe"].map(String::from);
    let r = run(&cmd).unwrap();
    assert_eq!(r.exit, 0);
    assert!(r.processes >= 2);
    assert!(r.peak_commit > 0);
}
