fn main() {
    let attributes =
        tauri_build::Attributes::new().app_manifest(tauri_build::AppManifest::new().commands(&[
            "start_install",
            "get_manager_state",
            "get_output_log_path",
            "set_manager_state",
            "list_installed_versions",
            "get_omniscience_install_progress",
            "delete_installed_version",
            "check_prerequisites",
            "inspect_source",
            "prepare_release",
            "check_latest_release",
            "launch_omniscience",
            "stop_all_omniscience",
            "add_omniscience_to_startup",
            "open_github_browser",
            "navigate_github_browser",
            "open_github_devtools",
            "is_github_artifact_installed",
            "install_github_artifact",
        ]));
    tauri_build::try_build(attributes).expect("failed to run tauri-build");
}
