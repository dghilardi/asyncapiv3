use asyncapiv3::spec::AsyncApiSpec;
use std::fs;
use std::fs::File;
use std::io::BufReader;
use std::path::Path;

#[test]
fn deserialize_asyncapi_v3_examples() {
    let mut paths = fs::read_dir("./test-res/3.0.0")
        .unwrap()
        .map(|entry| entry.expect("Cannot read direntry").path())
        .collect::<Vec<_>>();

    paths.sort();

    for path in paths {
        deserialize_spec(&path).unwrap_or_else(|_| panic!("Cannot deserialize spec {path:?}"));

        println!(" * {path:?} - Deserialized");
    }
}

fn deserialize_spec(entry: &Path) -> Result<AsyncApiSpec, Box<dyn std::error::Error>> {
    let file = File::open(entry)?;
    let reader = BufReader::new(file);
    let spec = serde_saphyr::from_reader::<_, AsyncApiSpec>(reader).inspect_err(|err| {
        println!("YAML error: {err}");
    })?;
    Ok(spec)
}

#[cfg(feature = "preserve_order")]
#[test]
fn preserve_order() {
    fn assert_eq_with_preserved_order(a: &AsyncApiSpec, b: &AsyncApiSpec) {
        assert_eq!(
            serde_saphyr::to_string(a).unwrap(),
            serde_saphyr::to_string(b).unwrap(),
        );
    }

    let spec = deserialize_spec(Path::new(
        "./test-res/3.0.0/kraken-websocket-request-reply-message-filter-in-reply-asyncapi.yml",
    ))
    .unwrap();

    assert_eq_with_preserved_order(&spec, &spec);

    // spec -> json string -> spec
    let roundtrip = serde_json::from_str(&serde_json::to_string(&spec).unwrap()).unwrap();
    assert_eq_with_preserved_order(&spec, &roundtrip);

    // spec -> json value -> spec
    let roundtrip = serde_json::from_value(serde_json::to_value(&spec).unwrap()).unwrap();
    assert_eq_with_preserved_order(&spec, &roundtrip);

    // spec -> yaml string -> spec
    let yaml = serde_saphyr::to_string(&spec).unwrap();
    let roundtrip = serde_saphyr::from_str(&yaml).unwrap();
    assert_eq_with_preserved_order(&spec, &roundtrip);

    // spec -> yaml value -> spec
    let value: serde_json::Value = serde_saphyr::from_str(&yaml).unwrap();
    let roundtrip = serde_saphyr::from_str(&serde_saphyr::to_string(&value).unwrap()).unwrap();
    assert_eq_with_preserved_order(&spec, &roundtrip);
}
