//! Test launcher for native and Linux host-network OCI nodes.
use std::{
    io::{BufRead, BufReader},
    net::SocketAddr,
    path::Path,
    process::{Child, Command, Stdio},
};
pub struct Process(pub Child, pub SocketAddr, Option<String>);
impl Drop for Process {
    fn drop(&mut self) {
        if let Some(name) = &self.2 {
            let _ = Command::new("docker").args(["rm", "-f", name]).status();
        }
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}
pub fn container(mode: &str, role: &str) -> bool {
    match mode {
        "native" => false,
        "oci" => true,
        "mixed" => role == "relay",
        "inverse" => role == "owner",
        _ => panic!("invalid deployment mode"),
    }
}
pub fn launch(dir: &Path, args: [&str; 4]) -> Process {
    let mode = std::env::var("ATTO_MODE").unwrap_or_else(|_| "native".into());
    let mut name = None;
    let mut cmd = if container(&mode, args[0]) {
        static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let id = format!(
            "atto-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        );
        let mut cmd = Command::new("docker");
        #[cfg(unix)]
        let user = {
            use std::os::unix::fs::MetadataExt;
            let m = dir.metadata().unwrap();
            format!("{}:{}", m.uid(), m.gid())
        };
        #[cfg(not(unix))]
        let user = String::from("65532:65532");
        let mount = format!(
            "{}:/run/atto:{}",
            dir.display(),
            if args[0] == "relay" { "ro" } else { "rw" }
        );
        cmd.args([
            "run",
            "--rm",
            "--name",
            &id,
            "--network",
            "host",
            "--read-only",
            "--cap-drop=ALL",
            "--security-opt=no-new-privileges",
            "--user",
            &user,
            "-v",
            &mount,
            "-w",
            "/run/atto",
            "atto-node:live",
        ]);
        name = Some(id);
        cmd
    } else {
        Command::new(std::env::var_os("ATTO_NODE").expect("set ATTO_NODE to absolute binary path"))
    };
    let child = cmd
        .current_dir(dir)
        .args([args[0], "127.0.0.1:0", ".", args[1], args[2], args[3]])
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut p = Process(child, "127.0.0.1:0".parse().unwrap(), name);
    let mut line = String::new();
    BufReader::new(p.0.stdout.take().unwrap())
        .read_line(&mut line)
        .unwrap();
    p.1 = line.trim().parse().expect("no readiness address");
    println!(
        "{} {} pid={} addr={} container={:?}",
        mode,
        args[0],
        p.0.id(),
        p.1,
        p.2
    );
    p
}
#[test]
fn topology() {
    for (mode, expected) in [
        ("native", [false, false]),
        ("oci", [true, true]),
        ("mixed", [false, true]),
        ("inverse", [true, false]),
    ] {
        assert_eq!(
            [container(mode, "owner"), container(mode, "relay")],
            expected
        )
    }
}
