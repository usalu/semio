#!/bin/zsh
compiler=$1
shift
compiler_args=("$@")
if (( compiler_args[(Ie)--test] )); then
  for (( position=1; position<=${#compiler_args}; position++ )); do
    case ${compiler_args[position]} in
      -Zthreads=0) compiler_args[position]=-Zthreads=1 ;;
      threads=0)
        if (( position > 1 )) && [[ ${compiler_args[position-1]} == -Z ]]; then
          compiler_args[position]=threads=1
        fi
        ;;
    esac
  done
  if [[ $OSTYPE == darwin* ]]; then
    for (( position=1; position<${#compiler_args}; position++ )); do
      if [[ ${compiler_args[position]} == --crate-name ]]; then
        case ${compiler_args[position+1]} in
          semio_s_artifact_process_process3d_editor|semio_hub_process_component|semio_hub_demonstrator_component)
            exec "${0:A:h}/editor-lld-rustc.py" "$compiler" "${compiler_args[@]}" ;;
          semio_hub_process_router)
            exec "${0:A:h}/editor-lld-rustc.py" "$compiler" "${compiler_args[@]}" -C strip=symbols ;;
          process3d_example_archive_door|process3d_history_archive_door|process3d_undo_latency|process3d_bearbeiten_pane_smoke|process3d_interaction_behavior|process3d_workpiece_window|process3d_workpiece_mesh_import|process3d_panels_inspection|process3d_panels_artifact|process3d_panels_catalogue|process3d_panels_workshop|original_host_configuration)
            if [[ $CARGO_PKG_NAME == semio-s-artifact-process-process3d-editor && $CARGO_MANIFEST_DIR == */🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust ]]; then
              if [[ ${PROCESS3D_LLD_INLINE_STRIP:-0} == 1 ]]; then
                SEMIO_PROCESS3D_LLD_INLINE_STRIP=1 exec "${0:A:h}/editor-lld-rustc.py" "$compiler" "${compiler_args[@]}" -C strip=symbols
              fi
              exec "${0:A:h}/editor-lld-rustc.py" "$compiler" "${compiler_args[@]}" -C strip=symbols
            fi ;;
        esac
        break
      fi
    done
  fi
fi
exec "$compiler" "${compiler_args[@]}"
