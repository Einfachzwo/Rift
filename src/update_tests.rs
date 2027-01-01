use super::*;

fn metadata() -> Value {
    json!({
        "tag_name":"v99.0.0","draft":false,"prerelease":false,
        "assets":[
            {"id":22,"name":"Rift-99.0.0-windows-x64.json","size":430,"state":"uploaded"},
            {"id":23,"name":"Rift-99.0.0-windows-x64.exe","size":7000,"state":"uploaded"},
            {"id":24,"name":"Rift-99.0.0-Portable.zip","size":30000000,"state":"uploaded"}
        ]
    })
}

#[test]
fn numeric_version_order_and_strict_stable_tags() {
    assert!(version("0.10.0") > version("0.9.9"));
    assert!(version("0.3.12") > version("0.3.9"));
    assert!(version(CURRENT).is_some());
    for v in [
        "",
        "1.1",
        "v1.0.0",
        "1.0.0-alpha",
        "1.2.3.4",
        "01.0.1",
        "+1.0.0",
        "1.2.3+build",
        "0.0.99999",
        "1.2.3/../",
    ] {
        assert!(version(v).is_none());
    }
    let bytes = serde_json::to_vec(&metadata()).unwrap();
    assert!(select(&bytes, "99.0.0").unwrap().is_none());
    assert!(select(&bytes, "100.0.0").unwrap().is_none());
    let selected = select(&bytes, "98.12.0").unwrap().unwrap();
    assert_eq!(selected.metadata.id, 22);
    assert_eq!(selected.binary.id, 23);
}

#[test]
fn skips_untrusted_or_unfinished_releases() {
    let bad = |v: &Value| select(&serde_json::to_vec(v).unwrap(), CURRENT).is_err();
    for field in ["draft", "prerelease"] {
        let mut v = metadata();
        v[field] = json!(true);
        assert!(bad(&v));
    }
    for (field, val) in [
        ("size", json!(MAX_EXE + 1)),
        ("id", json!(22)),
        ("state", json!("starter")),
        ("name", json!("../Rift-99.0.0-windows-x64.exe")),
        ("name", json!("Rift.exe")),
        ("id", json!(0)),
    ] {
        let mut v = metadata();
        v["assets"][1][field] = val;
        assert!(bad(&v));
    }
    let mut v = metadata();
    v["assets"][2] = v["assets"][1].clone();
    assert!(bad(&v));
    v["assets"] = json!([]);
    assert!(bad(&v));
    v = metadata();
    v["tag_name"] = json!("v99.0.0-preview");
    assert!(bad(&v));
}

#[test]
fn private_404_and_empty_release_list_are_distinct() {
    let empty = Client::Fixture(Box::new(|endpoint| match endpoint {
        Endpoint::Latest => Err(Failure::Missing),
        Endpoint::List => Ok(b"[]".to_vec()),
        Endpoint::Asset(_) => panic!("unexpected asset request"),
    }));
    assert_eq!(latest(&empty), Ok(None));
    let denied = Client::Fixture(Box::new(|_| Err(Failure::Missing)));
    assert_eq!(latest(&denied), Err(Failure::Access));
    let offline = Client::Fixture(Box::new(|_| Err(Failure::Offline)));
    assert_eq!(latest(&offline), Err(Failure::Offline));
}

#[test]
fn assets_reject_wrong_length_and_github_digest() {
    let data = b"test";
    let mut asset = Asset {
        id: 7,
        name: "x".into(),
        size: data.len(),
        state: "uploaded".into(),
        digest: Some(format!("sha256:{}", digest(data))),
    };
    assert!(asset.validate(data).is_ok());
    assert_eq!(asset.validate(b"fail"), Err(Failure::Invalid));
    asset.digest = None;
    assert_eq!(asset.validate(b"testing"), Err(Failure::Invalid));
}

#[test]
fn legacy_settings_and_opt_out_do_not_change_capture() {
    let cfg =
        crate::Settings::stored(&json!({"onboarded":true,"audio_mode":"discord","fps":60,"key":7}))
            .unwrap();
    assert!(cfg.auto_update);
    let mut changed = cfg.clone();
    changed.auto_update = false;
    assert!(!cfg.capture_changed(&changed));
    let saved = crate::Settings::stored(&serde_json::to_value(changed).unwrap()).unwrap();
    assert!(!saved.auto_update && saved.key == 7 && saved.audio_mode == "discord");
    let mut u = Updater::new(true, true, Path::new("."));
    u.state = State::Checking;
    let in_flight = u.generation;
    u.configure(false);
    assert_ne!(in_flight, u.generation);
    assert!(!u.auto && u.can_check());
    assert_eq!(u.info()["status"], "idle");
}

const EXTRA: &[u8] = b"Rift signed update test fixture";
pub(super) fn fixture_exe(mut data: Vec<u8>) -> Vec<u8> {
    data.extend_from_slice(EXTRA);
    data
}

// All test endpoints and the ephemeral publisher are compiled out of Rift.
pub(super) fn simulate(bytes: Vec<u8>, corrupt: bool) -> Result<Output> {
    let mut release = metadata();
    let sha = digest(&bytes);
    let capture = digest(include_bytes!("../capture.sha256"));
    let size = bytes.len();
    let (key, sig) = verify::tests::sign(
        format!("Rift update v1\nEinfachzwo/Rift\nwindows-x64\n99.0.0\n{size}\n{sha}\n{capture}\n")
            .as_bytes(),
    );
    let manifest=serde_json::to_vec(&json!({"format":1,"version":"99.0.0","size":size,"sha256":sha,"capture":capture,"signature":sig})).unwrap();
    release["assets"][0]["size"] = json!(manifest.len());
    release["assets"][0]["digest"] = json!(format!("sha256:{}", digest(&manifest)));
    release["assets"][1]["size"] = json!(size);
    let client = Client::Fixture(Box::new(move |endpoint| match endpoint {
        Endpoint::Latest => Ok(serde_json::to_vec(&release).unwrap()),
        Endpoint::Asset(22) => Ok(manifest.clone()),
        Endpoint::Asset(23) => {
            let mut download = bytes.clone();
            if corrupt {
                download[512] ^= 1;
            }
            Ok(download)
        }
        _ => panic!("unexpected request"),
    }));
    let Output::Available(offer) =
        check_with(client, |data, v| Manifest::parse_with_key(data, v, &key))?
    else {
        panic!("missing offer")
    };
    download(*offer)
}

#[test]
fn corrupted_download_never_becomes_ready() {
    let bytes = fs::read(env::current_exe().unwrap()).unwrap();
    assert!(matches!(simulate(bytes, true), Err(Failure::Invalid)));
}

#[test]
fn turning_off_updates_discards_pending_install() {
    let bytes = fs::read(env::current_exe().unwrap()).unwrap();
    let mut u = Updater::new(true, true, Path::new("."));
    u.state = State::Done(simulate(bytes, false));
    assert_eq!(u.info()["status"], "ready");
    assert!(!u.can_check());
    u.configure(false);
    assert_eq!(u.info()["status"], "idle");
}
