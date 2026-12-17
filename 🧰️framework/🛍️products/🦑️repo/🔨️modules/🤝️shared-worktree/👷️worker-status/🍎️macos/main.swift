import AppKit

let arguments = CommandLine.arguments
if Language.code == nil {
    FileHandle.standardError.write(Data("Set SEMIO_LANGUAGE to en or de. / SEMIO_LANGUAGE auf en oder de setzen.\n".utf8))
    exit(2)
}
if arguments.count == 3 && arguments[1] == "--self-test" { exit(selfTest(arguments[2])) }
if arguments.count != 1 { exit(2) }
MainActor.assumeIsolated {
    let application = NSApplication.shared
    application.setActivationPolicy(.accessory)
    let controller = StatusController()
    application.delegate = controller
    withExtendedLifetime(controller) { application.run() }
}
