#!/bin/sh
cd "${SEMIO_BUN_ORACLE_CWD:?}" || exit
if [ "${1-}" = "-e" ]; then
    import="import Ajv from'ajv';"
    case "${2-}" in
        *"$import"*)
            bundle=$(/bin/cat "${SEMIO_BUN_ORACLE_INLINE:?}") || exit
            before=${2%%"$import"*}
            after=${2#*"$import"}
            shift 2
            set -- -e "$bundle
$before$after" "$@"
            ;;
    esac
fi
exec "${SEMIO_BUN_ORACLE_BINARY:?}" --no-env-file "$@"
