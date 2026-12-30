//! Builds the `AsyaMail` QML module: the bridge objects, the QML files and their resources.
//!
//! Qt is found through `qmake` (set `QMAKE` to its full path to choose a Qt installation).

use cxx_qt_build::{CxxQtBuilder, QmlFile, QmlModule};

include!("qml_module.rs");

/// The path of the compiled `packaging/windows/asya-mail.rc`, which `packaging/windows/build.sh` sets.
const WINDOWS_RESOURCE: &str = "ASYA_MAIL_WINDOWS_RESOURCE";

fn main() -> Result<(), std::env::VarError> {
    // The system the application is for, not the one that builds it.
    let system = std::env::var("CARGO_CFG_TARGET_OS")?;
    let qml_files = QML_FILES
        .iter()
        .map(|&(path, singleton)| QmlFile::from(path).singleton(singleton));

    CxxQtBuilder::new_qml_module(
        QmlModule::new(QML_URI)
            .qml_files(qml_files)
            .depends(["QtQuick", "QtQuick.Templates"]),
    )
    .qt_module("Gui")
    .qt_module("Quick")
    .qt_module("QuickControls2")
    // The engine policy's network access manager.
    .qt_module("Network")
    // The view of a message's HTML.
    .qt_module("WebEngineCore")
    .qt_module("WebEngineQuick")
    .files(BRIDGE_FILES.iter().copied())
    .cpp_files(SHIM_FILES.iter().chain(system_shims(&system)).copied())
    .qrc_resources(RESOURCES.iter().copied())
    .build();

    // The program's icon, version and manifest. From here every build gets them, that for the tests too: without the manifest Windows says
    // it is version 8, and Qt WebEngine ends the program at the first message with HTML.
    println!("cargo::rerun-if-env-changed={WINDOWS_RESOURCE}");
    if system == "windows"
        && let Ok(resource) = std::env::var(WINDOWS_RESOURCE)
    {
        println!("cargo::rerun-if-changed={resource}");
        println!("cargo::rustc-link-arg-bin=asya-mail={resource}");
        println!("cargo::rustc-link-arg-bin=asya-mail=/MANIFEST:NO");
    }

    println!("cargo::rerun-if-changed=qml_module.rs");
    println!("cargo::rerun-if-changed=shims");
    Ok(())
}
