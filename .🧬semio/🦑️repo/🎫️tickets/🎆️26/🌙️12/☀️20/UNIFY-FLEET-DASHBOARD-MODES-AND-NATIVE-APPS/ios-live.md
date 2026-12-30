# Native iOS verification

Xcode 27.3 built the Fleet scheme for the arm64 simulator and compiled an unsigned release build for physical iOS. The Swift contract passed. The release executable contained neither the simulator launch flag nor the loopback dashboard URL. The regular connection form still requires HTTPS.

The Semio Fleet iPhone 18 Pro simulator booted with iOS 27.3. The installed org.semio.fleet app opened directly to Topology. The dashboard API and native view both reported 23 machines and 23 outlets. Across automatic refreshes the first outlet changed from 30.6 W to 30.9 W, matching the API and showing an updated observer. The simulator consumed and removed its single-use connection file. No power or machine control was exercised.

The running session keeps its access token in memory. Relaunching from the home screen after termination uses the normal sign-in screen. The ticket's launch-ios.py rebuilds, installs, and reconnects the named simulator from the repository root using the running local web service. No global developer directory was changed. No physical iPhone was provisioned.
