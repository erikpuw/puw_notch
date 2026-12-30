use std::env::var;
use std::path::{Path, PathBuf};
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=assets/puw.res");
    println!("cargo:rerun-if-changed=Cargo.toml");
    println!("cargo:rerun-if-changed=src/render/liquid.hlsl");
    println!("cargo:rerun-if-changed=src/render/halo.hlsl");
    let dir = PathBuf::from(var("CARGO_MANIFEST_DIR").unwrap());
    let out_dir = PathBuf::from(var("OUT_DIR").unwrap());
    compile_shaders(&dir, &out_dir);
    let mut res = std::fs::read(dir.join("assets").join("puw.res")).unwrap();
    res.extend(resource(16, 1, &version_info()));
    let out = out_dir.join("puw.res");
    std::fs::write(&out, res).unwrap();
    println!("cargo:rustc-link-arg-bins={}", out.display());
}

fn find_fxc() -> Option<PathBuf> {
    let kits = Path::new(r"C:\Program Files (x86)\Windows Kits\10\bin");
    if let Ok(entries) = std::fs::read_dir(kits) {
        let mut versions: Vec<PathBuf> = entries
            .filter_map(|e| e.ok().map(|e| e.path().join("x64").join("fxc.exe")))
            .filter(|p| p.exists())
            .collect();
        versions.sort();
        if let Some(fxc) = versions.pop() {
            return Some(fxc);
        }
    }
    None
}

fn find_vcvars64() -> Option<PathBuf> {
    let vswhere = Path::new(r"C:\Program Files (x86)\Microsoft Visual Studio\Installer\vswhere.exe");
    if !vswhere.exists() {
        return None;
    }
    let out = Command::new(vswhere)
        .args([
            "-latest",
            "-products",
            "*",
            "-requires",
            "Microsoft.VisualStudio.Component.VC.Tools.x86.x64",
            "-property",
            "installationPath",
        ])
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let root = String::from_utf8_lossy(&out.stdout).trim().to_owned();
    if root.is_empty() {
        return None;
    }
    let vcvars = PathBuf::from(root).join(r"VC\Auxiliary\Build\vcvars64.bat");
    vcvars.exists().then_some(vcvars)
}

fn compile_shaders(manifest_dir: &Path, out_dir: &Path) {
    let liquid = manifest_dir.join("src").join("render").join("liquid.hlsl");
    let halo = manifest_dir.join("src").join("render").join("halo.hlsl");
    let jobs: [(&Path, &str, &str, &str); 5] = [
        (&liquid, "vs_4_0", "vs_main", "liquid_vs.cso"),
        (&liquid, "ps_4_0", "ps_blur", "liquid_ps_blur.cso"),
        (&liquid, "ps_4_0", "ps_main", "liquid_ps_main.cso"),
        (&halo, "vs_4_0", "vs_main", "halo_vs.cso"),
        (&halo, "ps_4_0", "ps_main", "halo_ps_main.cso"),
    ];
    if let Some(fxc) = find_fxc() {
        for (src, target, entry, out_name) in jobs {
            let out = out_dir.join(out_name);
            let output = Command::new(&fxc)
                .args(["/nologo", "/O3", "/T", target, "/E", entry, "/Fo"])
                .arg(&out)
                .arg(src)
                .output()
                .expect("failed to run fxc.exe");
            if !output.status.success() {
                panic!(
                    "fxc.exe failed for {out_name}: {}{}",
                    String::from_utf8_lossy(&output.stdout),
                    String::from_utf8_lossy(&output.stderr)
                );
            }
        }
        return;
    }
    let Some(vcvars) = find_vcvars64() else {
        panic!("Could not find fxc.exe in Windows Kits or vcvars64.bat to compile HLSL shaders");
    };
    let mut script = format!("@echo off\r\ncall \"{}\" >nul\r\n", vcvars.display());
    for (src, target, entry, out_name) in jobs {
        let out = out_dir.join(out_name);
        script.push_str(&format!(
            "fxc.exe /nologo /O3 /T {target} /E {entry} /Fo \"{}\" \"{}\" || exit /b 1\r\n",
            out.display(),
            src.display()
        ));
    }
    let bat = out_dir.join("compile_shaders.bat");
    std::fs::write(&bat, script).expect("failed to write compile_shaders.bat");
    let output = Command::new("cmd.exe")
        .args(["/C"])
        .arg(&bat)
        .output()
        .expect("failed to run cmd.exe for fxc.exe");
    if !output.status.success() {
        panic!(
            "Shader compilation failed: {}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
    }
}

fn resource(kind: u16, name: u16, data: &[u8]) -> Vec<u8> {
    let mut b = Vec::new();
    b.extend((data.len() as u32).to_le_bytes());
    b.extend(32u32.to_le_bytes());
    for w in [0xFFFF, kind, 0xFFFF, name] {
        b.extend(w.to_le_bytes());
    }
    b.extend(0u32.to_le_bytes());
    b.extend(0x0030u16.to_le_bytes());
    b.extend(0x0409u16.to_le_bytes());
    b.extend([0; 8]);
    b.extend(data);
    pad4(&mut b);
    b
}

fn pad4(b: &mut Vec<u8>) {
    b.resize(b.len().next_multiple_of(4), 0);
}

fn utf16z(s: &str) -> Vec<u8> {
    s.encode_utf16().chain([0]).flat_map(u16::to_le_bytes).collect()
}

fn node(key: &str, value: &[u8], value_len: usize, text: bool, children: &[Vec<u8>]) -> Vec<u8> {
    let mut b = vec![0; 6];
    b.extend(utf16z(key));
    pad4(&mut b);
    b.extend(value);
    for c in children {
        pad4(&mut b);
        b.extend(c);
    }
    let len = b.len() as u16;
    b[0..2].copy_from_slice(&len.to_le_bytes());
    b[2..4].copy_from_slice(&(value_len as u16).to_le_bytes());
    b[4..6].copy_from_slice(&(text as u16).to_le_bytes());
    b
}

fn version_info() -> Vec<u8> {
    let part = |k: &str| var(k).unwrap().parse::<u32>().unwrap();
    let (major, minor, patch) = (part("CARGO_PKG_VERSION_MAJOR"), part("CARGO_PKG_VERSION_MINOR"), part("CARGO_PKG_VERSION_PATCH"));
    let (ms, ls) = (major << 16 | minor, patch << 16);
    let fixed: Vec<u8> = [0xFEEF04BD, 0x0001_0000, ms, ls, ms, ls, 0x3F, 0, 0x0004_0004, 1, 0, 0, 0].into_iter().flat_map(u32::to_le_bytes).collect();
    let version = var("CARGO_PKG_VERSION").unwrap();
    let exe = format!("{}.exe", var("CARGO_PKG_NAME").unwrap());
    let strings: Vec<Vec<u8>> = [
        ("CompanyName", "erikpuw"),
        ("FileDescription", "PUW Notch"),
        ("FileVersion", &version),
        ("InternalName", "puw_notch"),
        ("LegalCopyright", "Copyright (c) 2026 erikpuw. MIT License."),
        ("OriginalFilename", &exe),
        ("ProductName", "PUW Notch"),
        ("ProductVersion", &version),
    ]
    .iter()
    .map(|(k, v)| {
        let value = utf16z(v);
        node(k, &value, value.len() / 2, true, &[])
    })
    .collect();
    let table = node("040904B0", &[], 0, true, &strings);
    let string_info = node("StringFileInfo", &[], 0, true, &[table]);
    let translation = [0x0409u16, 0x04B0].into_iter().flat_map(u16::to_le_bytes).collect::<Vec<u8>>();
    let var_info = node("VarFileInfo", &[], 0, true, &[node("Translation", &translation, 4, false, &[])]);
    node("VS_VERSION_INFO", &fixed, fixed.len(), false, &[string_info, var_info])
}
