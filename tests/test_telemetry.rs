#![cfg(feature = "telemetry")]

use std::process::Command;

use pragma_common::telemetry::init_telemetry;

const CHILD_ENV: &str = "PRAGMA_COMMON_TELEMETRY_TEST_CHILD";

#[test]
fn init_telemetry_builds_and_shuts_down_tonic_otlp_providers() {
    if std::env::var_os(CHILD_ENV).is_some() {
        let rt = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .enable_all()
            .build()
            .expect("build multi-thread tokio runtime");

        rt.block_on(async {
            let mut providers =
                init_telemetry("test-app", Some("http://127.0.0.1:4317".to_string()))
                    .expect("init_telemetry should build tonic OTLP providers");

            assert!(providers.tracer_provider.is_some());
            assert!(providers.logger_provider.is_some());
            assert!(providers.metrics_provider.is_some());

            providers
                .shutdown()
                .expect("ProviderSet::shutdown should succeed");
            assert!(providers.tracer_provider.is_none());
            assert!(providers.logger_provider.is_none());
            assert!(providers.metrics_provider.is_none());
        });
        return;
    }

    let current_exe = std::env::current_exe().expect("locate current test executable");
    let mut cmd = Command::new(current_exe);
    for (key, _) in std::env::vars_os() {
        let bytes = key.as_encoded_bytes();
        if bytes
            .get(..5)
            .is_some_and(|prefix| prefix.eq_ignore_ascii_case(b"OTEL_"))
            || bytes.eq_ignore_ascii_case(b"RUST_LOG")
        {
            cmd.env_remove(&key);
        }
    }

    let output = cmd
        .env(CHILD_ENV, "1")
        .env("RUST_LOG", "off")
        .args([
            "--exact",
            "init_telemetry_builds_and_shuts_down_tonic_otlp_providers",
            "--test-threads=1",
            "--nocapture",
        ])
        .output()
        .expect("spawn isolated telemetry smoke-test subprocess");

    assert!(
        output.status.success(),
        "isolated telemetry smoke test failed (status: {})\nstdout:\n{}\nstderr:\n{}",
        output.status,
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr),
    );
}
