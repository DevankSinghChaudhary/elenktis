pub fn get_os(os: &str) {
    match os {
        "linux" => os_result(OperatingSys::Linux),
        "windows" => os_result(OperatingSys::Windows),
        "macos" => os_result(OperatingSys::Macos),
        _ => os_result(OperatingSys::None),
    }
}

fn os_result(os_types: OperatingSys) {
    match os_types {
        OperatingSys::Linux => println!("Running on Linux."),
        OperatingSys::Windows => println!("Running on Windows."),
        OperatingSys::Macos => println!("Running on MacOS."),
        OperatingSys::None => println!("Running on unknown Operating System."),
    }
}

enum OperatingSys {
    Linux,
    Macos,
    Windows,
    None,
}
