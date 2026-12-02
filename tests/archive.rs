use smavgs::{
    archive,
    context::{self, Index},
};
use std::fs;
#[test]
fn exact_deterministic_archive_with_history_and_empty_directory() {
    let tmp = tempfile::tempdir().unwrap();
    let d = tmp.path();
    let root = d.join("source");
    fs::create_dir_all(root.join("empty")).unwrap();
    for i in 0..40 {
        fs::write(
            root.join(format!("v{i:02}.txt")),
            format!("{}iteration {i}\n", "same line\n".repeat(120)),
        )
        .unwrap();
    }
    fs::write(root.join("blob"), [0, 255, 128, 3, 0]).unwrap();
    let a = d.join("a.smavg");
    let stats = archive::pack(&root, &a).unwrap();
    assert_eq!(stats.files, 41);
    assert!(stats.archive_bytes < stats.logical_bytes);
    let b = d.join("b.smavg");
    assert_eq!(archive::pack(&root, &b).unwrap().sha256, stats.sha256);
    let restored = d.join("out");
    archive::restore(&a, &restored).unwrap();
    assert!(restored.join("empty").is_dir());
    for f in fs::read_dir(&root)
        .unwrap()
        .flatten()
        .filter(|f| f.path().is_file())
    {
        assert_eq!(
            fs::read(f.path()).unwrap(),
            fs::read(restored.join(f.file_name())).unwrap()
        );
    }
    let one = d.join("selected");
    archive::extract(&a, "blob", &one).unwrap();
    assert_eq!(fs::read(&one).unwrap(), [0, 255, 128, 3, 0]);
    assert!(archive::extract(&a, "v03.txt", &one).is_err());
    assert!(archive::restore(&a, &restored).is_err());
    assert!(archive::pack(&root, &a).is_err());
}
#[test]
fn corruption_and_stale_indexes_do_not_publish() {
    let t = tempfile::tempdir().unwrap();
    let root = t.path().join("source");
    fs::create_dir(&root).unwrap();
    fs::write(root.join("note"), "a note\n").unwrap();
    let a = t.path().join("a.smavg");
    archive::pack(&root, &a).unwrap();
    let mut data = fs::read(&a).unwrap();
    *data.last_mut().unwrap() ^= 1;
    fs::write(&a, &data).unwrap();
    assert!(archive::verify(&a).is_err());
    let out = t.path().join("out");
    assert!(archive::restore(&a, &out).is_err());
    assert!(!out.exists());
    let index = Index::scan(&root).unwrap();
    fs::write(root.join("note"), "drift\n").unwrap();
    assert!(context::expand(&index, &root, "note", &out).is_err());
    assert!(!out.exists());
    assert!(index.get("../note").is_err());
}
#[cfg(unix)]
#[test]
fn preserves_internal_links_and_ordinary_mode_bits() {
    use std::os::unix::fs::{symlink, PermissionsExt};
    let t = tempfile::tempdir().unwrap();
    let d = t.path();
    let root = d.join("s");
    fs::create_dir_all(root.join("bin")).unwrap();
    fs::write(root.join("bin/tool"), "test").unwrap();
    fs::set_permissions(root.join("bin/tool"), fs::Permissions::from_mode(0o751)).unwrap();
    symlink("bin/tool", root.join("link")).unwrap();
    symlink("link", root.join("chain")).unwrap();
    let a = d.join("a");
    archive::pack(&root, &a).unwrap();
    let out = d.join("out");
    archive::restore(&a, &out).unwrap();
    assert_eq!(fs::read(out.join("chain")).unwrap(), b"test");
    assert_eq!(
        fs::metadata(out.join("bin/tool"))
            .unwrap()
            .permissions()
            .mode()
            & 0o777,
        0o751
    );
}
