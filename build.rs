use prost_build::Config;

fn main() {
    Config::new()
        .type_attribute(
            ".",
            "#[derive(serde::Serialize)] #[serde(rename_all = \"snake_case\")]",
        )
        .compile_protos(&["build/gtfs-realtime.proto"], &["build/"])
        .unwrap();
}
