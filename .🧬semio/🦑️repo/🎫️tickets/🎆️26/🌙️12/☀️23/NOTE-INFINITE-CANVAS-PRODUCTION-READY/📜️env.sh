export SEMIO_MACHINE_STATE_DIRECTORY="$(readlink node_modules | sed "s|/b/d/m/j/.*||")"
export SEMIO_LANGUAGE=en SEMIO_PLUGIN=note SEMIO_RENDERER=react S_OS_PORT=6080 SEMIO_VITE_HMR=0
