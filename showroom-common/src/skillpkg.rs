//! Agent Skill 包：仓库 `skills/showroom-publisher/` 是唯一源，编译期内嵌，
//! 供两端消费——CLI `showroom skill install` 直接落盘文件，showroomctl 经
//! `/_api/tool/showroom-publisher.zip` 下发同一份内容的 zip（Agent Skills 规范：
//! https://agentskills.io/specification——包内单一顶层目录，根为 SKILL.md，
//! frontmatter `name` 与目录名一致）。
#![cfg(not(target_arch = "wasm32"))]

#[cfg(test)]
const DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../skills/showroom-publisher");

/// Skill 目录名 = zip 内顶层目录名 = SKILL.md frontmatter `name`。
pub const SKILL_NAME: &str = "showroom-publisher";
/// `/_api/tool/<name>` 白名单里的包名。
pub const SKILL_ZIP: &str = "showroom-publisher.zip";

/// 包内一个文件（`path` 相对 Skill 目录，`/` 分隔）。
pub struct SkillFile {
    pub path: &'static str,
    pub bytes: &'static [u8],
    /// 落盘权限：可执行脚本 0755，其余 0644。
    pub exec: bool,
}

macro_rules! file {
    ($path:literal, $exec:expr) => {
        SkillFile {
            path: $path,
            bytes: include_bytes!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../skills/showroom-publisher/",
                $path
            )),
            exec: $exec,
        }
    };
}

/// 包内全部文件（新增文件必须登记在此；测试对目录全量对拍防漏）。
pub static FILES: &[SkillFile] = &[
    file!("SKILL.md", false),
    file!("references/cli.md", false),
    file!("scripts/install-cli.sh", true),
];

fn crc32(data: &[u8]) -> u32 {
    let mut table = [0u32; 256];
    for (i, t) in table.iter_mut().enumerate() {
        let mut c = i as u32;
        for _ in 0..8 {
            c = if c & 1 != 0 {
                0xEDB8_8320 ^ (c >> 1)
            } else {
                c >> 1
            };
        }
        *t = c;
    }
    let mut crc = 0xFFFF_FFFFu32;
    for &b in data {
        crc = table[((crc ^ b as u32) & 0xFF) as usize] ^ (crc >> 8);
    }
    !crc
}

fn u16le(out: &mut Vec<u8>, v: u16) {
    out.extend_from_slice(&v.to_le_bytes());
}

fn u32le(out: &mut Vec<u8>, v: u32) {
    out.extend_from_slice(&v.to_le_bytes());
}

/// 生成 `showroom-publisher.zip`（仅存储不压缩：体积小，且字节确定——同源同包）。
pub fn zip_bytes() -> Vec<u8> {
    let mut out = Vec::new();
    let mut central = Vec::new();
    for f in FILES {
        let name = format!("{SKILL_NAME}/{}", f.path);
        let crc = crc32(f.bytes);
        let len = f.bytes.len() as u32;
        let offset = out.len() as u32;
        // 本地文件头：version needed 2.0、method 0（存储）、时间戳固定 1980-01-01 00:00（字节确定）
        u32le(&mut out, 0x0403_4B50);
        u16le(&mut out, 20);
        u16le(&mut out, 0x0800); // bit 11：文件名为 UTF-8
        u16le(&mut out, 0);
        u16le(&mut out, 0);
        u16le(&mut out, 0x21);
        u32le(&mut out, crc);
        u32le(&mut out, len);
        u32le(&mut out, len);
        u16le(&mut out, name.len() as u16);
        u16le(&mut out, 0);
        out.extend_from_slice(name.as_bytes());
        out.extend_from_slice(f.bytes);

        // 中央目录项：made by = UNIX（3）zip 3.0；外部属性高 16 位 = 文件模式
        u32le(&mut central, 0x0201_4B50);
        u16le(&mut central, 0x031E);
        u16le(&mut central, 20);
        u16le(&mut central, 0x0800);
        u16le(&mut central, 0);
        u16le(&mut central, 0);
        u16le(&mut central, 0x21);
        u32le(&mut central, crc);
        u32le(&mut central, len);
        u32le(&mut central, len);
        u16le(&mut central, name.len() as u16);
        u16le(&mut central, 0); // extra
        u16le(&mut central, 0); // comment
        u16le(&mut central, 0); // disk
        u16le(&mut central, 0); // internal attrs
        let mode: u32 = if f.exec { 0o100_755 } else { 0o100_644 };
        u32le(&mut central, mode << 16);
        u32le(&mut central, offset);
        central.extend_from_slice(name.as_bytes());
    }
    let cd_offset = out.len() as u32;
    out.extend_from_slice(&central);
    // 中央目录结束记录
    u32le(&mut out, 0x0605_4B50);
    u16le(&mut out, 0);
    u16le(&mut out, 0);
    u16le(&mut out, FILES.len() as u16);
    u16le(&mut out, FILES.len() as u16);
    u32le(&mut out, central.len() as u32);
    u32le(&mut out, cd_offset);
    u16le(&mut out, 0);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn le16(b: &[u8], i: usize) -> usize {
        u16::from_le_bytes([b[i], b[i + 1]]) as usize
    }

    fn le32(b: &[u8], i: usize) -> u32 {
        u32::from_le_bytes([b[i], b[i + 1], b[i + 2], b[i + 3]])
    }

    /// 解析存储法 zip 的本地文件头序列，返回 (文件名, 数据)。
    fn entries(zip: &[u8]) -> Vec<(String, &[u8])> {
        let mut out = vec![];
        let mut i = 0;
        while le32(zip, i) == 0x0403_4B50 {
            assert_eq!(le16(zip, i + 8), 0, "仅存储法");
            let n = le16(zip, i + 26);
            let e = le16(zip, i + 28);
            let start = i + 30 + n + e;
            let len = le32(zip, i + 18) as usize;
            out.push((
                String::from_utf8_lossy(&zip[i + 30..i + 30 + n]).into_owned(),
                &zip[start..start + len],
            ));
            i = start + len;
        }
        assert_eq!(le32(zip, i), 0x0201_4B50, "本地头之后是中央目录");
        out
    }

    #[test]
    fn files_match_repo_dir_exactly() {
        // 登记项与磁盘逐字节一致
        for f in FILES {
            let p = std::path::Path::new(DIR).join(f.path);
            assert_eq!(
                std::fs::read(&p).unwrap(),
                f.bytes,
                "{} 与仓库不一致",
                f.path
            );
        }
        // references/cli.md 是 docs/cli-reference.md 的随包副本：两处必须逐字节一致
        let doc = std::fs::read(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../docs/cli-reference.md"
        ))
        .unwrap();
        let cli_ref = FILES
            .iter()
            .find(|f| f.path == "references/cli.md")
            .unwrap();
        assert_eq!(
            cli_ref.bytes, doc,
            "references/cli.md 与 docs/cli-reference.md 不一致，改文档后须同步复制"
        );
        // 目录内没有未登记的文件
        let mut on_disk: Vec<String> = vec![];
        for e in std::fs::read_dir(DIR).unwrap() {
            let e = e.unwrap();
            let rel = e
                .path()
                .strip_prefix(DIR)
                .unwrap()
                .to_string_lossy()
                .into_owned();
            if e.path().is_dir() {
                for c in std::fs::read_dir(e.path()).unwrap() {
                    on_disk.push(format!(
                        "{rel}/{}",
                        c.unwrap().file_name().to_string_lossy()
                    ));
                }
            } else {
                on_disk.push(rel);
            }
        }
        on_disk.sort();
        let mut listed: Vec<String> = FILES.iter().map(|f| f.path.to_string()).collect();
        listed.sort();
        assert_eq!(on_disk, listed, "skills/ 目录新增/删除文件须同步登记 FILES");
    }

    #[test]
    fn frontmatter_name_matches_dir() {
        let md = String::from_utf8_lossy(FILES[0].bytes);
        assert!(
            md.starts_with("---\nname: showroom-publisher\n"),
            "SKILL.md 须以 name: {SKILL_NAME} 开头"
        );
        assert!(md.contains("\ndescription: ") && md.contains("\n---\n"));
    }

    #[test]
    fn zip_is_single_root_dir_matching_files() {
        let zip = zip_bytes();
        assert!(zip.starts_with(b"PK\x03\x04"));
        let got = entries(&zip);
        assert_eq!(got.len(), FILES.len());
        for ((name, data), f) in got.iter().zip(FILES) {
            assert_eq!(*name, format!("{SKILL_NAME}/{}", f.path));
            assert_eq!(*data, f.bytes);
        }
        assert_eq!(crc32(b"123456789"), 0xCBF4_3926);

        // 中央目录：紧随最后一个本地条目；每项的属性/偏移与文件一一对应
        let mut i = 0;
        let mut offsets = vec![];
        while le32(&zip, i) == 0x0403_4B50 {
            offsets.push(i);
            i += 30 + le16(&zip, i + 26) + le16(&zip, i + 28) + le32(&zip, i + 18) as usize;
        }
        let cd_start = i;
        for (k, f) in FILES.iter().enumerate() {
            let c = cd_start + k * 46 + got[..k].iter().map(|(n, _)| n.len()).sum::<usize>();
            assert_eq!(le32(&zip, c), 0x0201_4B50, "CD 签名");
            assert_eq!(le16(&zip, c + 4), 0x031E, "made by = UNIX");
            assert_eq!(le16(&zip, c + 10), 0, "method 存储");
            assert_eq!(le32(&zip, c + 24) as usize, f.bytes.len());
            let want_mode: u32 = if f.exec { 0o100_755 } else { 0o100_644 };
            assert_eq!(
                le32(&zip, c + 38) >> 16,
                want_mode,
                "{} 外部属性模式",
                f.path
            );
            assert_eq!(
                le32(&zip, c + 42) as usize,
                offsets[k],
                "{} 本地头偏移",
                f.path
            );
        }
        let cd_size = FILES
            .iter()
            .map(|f| 46 + SKILL_NAME.len() + 1 + f.path.len())
            .sum::<usize>();
        let eocd = cd_start + cd_size;
        assert_eq!(le32(&zip, eocd), 0x0605_4B50, "EOCD 紧随中央目录");
        assert_eq!(le16(&zip, eocd + 8), FILES.len(), "本盘条目数");
        assert_eq!(le16(&zip, eocd + 10), FILES.len(), "总条目数");
        assert_eq!(le32(&zip, eocd + 12) as usize, cd_size, "中央目录大小");
        assert_eq!(le32(&zip, eocd + 16) as usize, cd_start, "中央目录偏移");
        assert_eq!(zip.len(), eocd + 22, "EOCD 后无多余字节");
    }

    /// 与独立实现交叉验证：python zipfile（标准库）能原样读回全部条目与模式位。
    #[test]
    fn zip_read_back_by_python_zipfile() {
        let mut cmd = std::process::Command::new("python3");
        cmd.args([
            "-I",
            "-c",
            "import io,sys,zipfile\nz=zipfile.ZipFile(io.BytesIO(sys.stdin.buffer.read()))\nassert z.testzip() is None\nprint(','.join(i.filename+':'+oct(i.external_attr>>16) for i in z.infolist()))",
        ])
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped());
        let mut child = cmd.spawn().unwrap();
        std::io::Write::write_all(&mut child.stdin.take().unwrap(), &zip_bytes()).unwrap();
        let out = String::from_utf8_lossy(&child.wait_with_output().unwrap().stdout).into_owned();
        let want: Vec<String> = FILES
            .iter()
            .map(|f| {
                let mode = if f.exec { 0o100755 } else { 0o100644 };
                format!("{SKILL_NAME}/{}:0o{:o}", f.path, mode)
            })
            .collect();
        assert_eq!(out.trim(), want.join(","));
    }
}
