from pathlib import Path
import subprocess,sys,plistlib,json
source=Path(sys.argv[1])/'📱️mobile'/'ios'
target=Path(__file__).parent/'🗑️generated'/('Fleet Preview.app' if len(sys.argv)<3 else sys.argv[2])/'Contents'
(target/'MacOS').mkdir(parents=True,exist_ok=True)
(target/'Info.plist').write_bytes(plistlib.dumps(dict(CFBundleName="Fleet Preview",CFBundleExecutable="FleetPreview",CFBundleIdentifier="org.semio.fleet.preview",CFBundlePackageType="APPL",NSAppTransportSecurity=dict(NSAllowsLocalNetworking=True))))
api=(source/'Fleet.swift').read_text().replace('url.scheme?.lowercased() == "https",','url.absoluteString == "http://127.0.0.1:7820",')
view=(source/'Dashboard.swift').read_text().replace('@State ', '@PreviewState ').replace('import SwiftUI','import SwiftUI\nprivate typealias PreviewState<T> = SwiftUI.State<T>')
view=view.replace('private var section = "machines"','private var section = "topology"')
view=view.replace('WindowGroup { Dashboard() }','WindowGroup("Fleet · macOS Preview") { Dashboard().frame(minWidth: 450, minHeight: 620) }.defaultSize(width: 475, height: 780)')
view=view.replace('@PreviewState private var api: FleetAPI?', '''@PreviewState private var api: FleetAPI? = try? FleetAPI(endpoint:"http://127.0.0.1:7820", token: String(contentsOfFile: '''+json.dumps(str(Path.cwd()/'.cache/dashboard/access'),ensure_ascii=False)+''', encoding:.utf8))''')
view=view.replace('@AppStorage("fleet.language") private var language = ""','@AppStorage("fleet.language") private var language = Locale.preferredLanguages.first?.hasPrefix("de") == true ? "de" : "en"')
subprocess.run(['swiftc','-parse-as-library','-swift-version','5','-module-name','FleetPreview','-o',str(target/'MacOS'/'FleetPreview'),'-'],input=api+'\n'+view,text=True,check=True)
