use std::process::Command;
use std::{env, path::PathBuf};

fn main() {
    // The proto files defining the message types we want to support.
    let roots = ["protos/perfetto/trace/trace.proto"];
    let protoc = &protoc_bin_vendored::protoc_bin_path().unwrap();
    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR must be set by cargo"));
    let depfile_path = out_dir.join("perfetto_protos.deps");

    // Find the transitive deps of `roots`.
    let dependency_out_arg = format!("--dependency_out={}", depfile_path.display());
    let child = Command::new(protoc)
        .arg(dependency_out_arg)
        .arg("--descriptor_set_out=/dev/null")
        .args(roots)
        .spawn()
        .unwrap();
    let result = child.wait_with_output().unwrap();
    assert!(result.status.success());
    let output = std::fs::read_to_string(&depfile_path).unwrap();
    let output = output.replace("\\\n", " ");
    let output = output.replace("/dev/null: ", "");
    let files: Vec<&str> = output.split_ascii_whitespace().collect();

    // Generate Rust code from protos.
    protobuf_codegen::Codegen::new()
        .protoc()
        .protoc_path(protoc)
        .include(".")
        .inputs(&files)
        .cargo_out_dir("protos")
        .run_from_script();
}
