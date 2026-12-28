export const PLAYGROUND_SESSION = {
 "variant": "cad",
 "registryPluginId": "cad",
 "defaultAppId": "s.cad.cad@1/*#editor",
 "hostMode": false,
 "plugins": [
  {
   "pluginId": "cad",
   "moduleUrl": "/🔌️plugin-modules/📐️cad/🌉️bridge.js",
   "contributes": [],
   "consumes": [
    "cad.computer"
   ],
   "activationEvents": [
    "on-artifact-kind:3d.cad",
    "on-artifact-kind:s.cad.cad",
    "on-artifact-create:s.cad.cad"
   ],
   "dependencies": []
  }
 ]
};
