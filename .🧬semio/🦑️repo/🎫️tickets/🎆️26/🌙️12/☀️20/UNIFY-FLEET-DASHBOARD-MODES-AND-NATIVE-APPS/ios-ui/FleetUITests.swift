import XCTest

final class FleetUITests: XCTestCase {
    func testScreens() {
        let app = XCUIApplication(bundleIdentifier: "org.semio.fleet")
        continueAfterFailure = false
        app.activate()
        func tap(_ id: String) {
            let item = app.descendants(matching: .any)[id]
            XCTAssertTrue(item.waitForExistence(timeout: 10), id)
            item.tap()
        }
        for tab in ["overview", "machines", "topology", "events"] {
            let item = app.descendants(matching: .any)["tab.\(tab)"]
            XCTAssertTrue(item.waitForExistence(timeout: 15), "Missing \(tab) tab")
            item.tap()
            snapshot(tab)
            if tab == "overview" {
                XCTAssertTrue(app.descendants(matching: .any)["metric.power"].waitForExistence(timeout: 15))
                XCTAssertTrue(app.descendants(matching: .any)["archive"].exists)
                XCTAssertTrue(app.descendants(matching: .any)["history.machine"].exists)
                tap("metric.power")
                snapshot("power")
                tap("metric.memory")
                tap("metric.cpu")
                tap("settings")
                tap("appearance.dark")
                snapshot("appearance")
                tap("settings.done")
                snapshot("dark")
                tap("settings")
                tap("appearance.system")
                tap("settings.done")
                tap("archive")
                snapshot("history")
                tap("archive.apply")
                tap("archive.live")
                XCTAssertTrue(app.descendants(matching: .any)["metric.cpu"].waitForExistence(timeout: 12))
            }
            if tab == "topology" {
                XCTAssertTrue(app.descendants(matching: .any)["topology.graph"].waitForExistence(timeout: 10))
                let channel = app.buttons.matching(NSPredicate(format:"identifier BEGINSWITH 'channel.'")).firstMatch
                XCTAssertTrue(channel.waitForExistence(timeout: 10))
                channel.tap()
                snapshot("channel")
                tap("mesh")
                snapshot("mesh")
            }
            if tab == "machines" {
                let row = app.descendants(matching: .any)["machine.g1-m03"]
                XCTAssertTrue(row.waitForExistence(timeout: 15))
                row.tap()
                XCTAssertTrue(app.descendants(matching: .any)["open.controls"].waitForExistence(timeout: 10))
                snapshot("machine-g1-m03")
                tap("drawer.aiAccounts")
                XCTAssertTrue(app.staticTexts["codex-cli"].waitForExistence(timeout: 10))
                app.swipeUp()

                app.swipeDown()
                tap("drawer.aiAccounts")
                tap("open.controls")
                snapshot("commands")
                XCTAssertFalse(app.buttons["send.prompt"].isEnabled)
                XCTAssertFalse(app.buttons["start.server"].isEnabled)
                XCTAssertTrue(app.descendants(matching: .any)["prompt.field"].isHittable)
                let back = app.navigationBars.buttons.firstMatch
                XCTAssertTrue(back.waitForExistence(timeout: 10))
                back.tap()
                XCTAssertTrue(app.descendants(matching: .any)["machine.filters"].exists)
                tap("machine.sort")
                tap("sort.memory")
                snapshot("memory-index")
            }
        }
        tap("tab.overview")
    }

    private func snapshot(_ name: String) {
        Thread.sleep(forTimeInterval: 0.8)
        let attachment = XCTAttachment(screenshot: XCUIScreen.main.screenshot())
        attachment.name = name
        attachment.lifetime = .keepAlways
        add(attachment)
    }
}
