#!/bin/zsh
# [DEBUG] runs the xlsx Rust gate for the move-sheet work under the host guard; the unit test saves the reordered workbooks into $SEMIO_XLSX_MOVE_SAVE_DIR for the openpyxl oracle
T=${0:A:h}; R=/Users/ueli/Documents/semio; O=$T/🗑️generated/move-rename; mkdir -p $O/saved
export SEMIO_XLSX_MOVE_SAVE_DIR=$O/saved
STEP=${1:-test}
cd $R && MIN_DISK_GIB=${MIN_DISK_GIB:-20} SLOTS=2 $T/claude-resource-guard.sh repo run @semio-tech/stdio-xlsx-rs:$STEP --lang=en --output=stream > $O/$STEP.log 2>&1; code=$?
echo "$STEP exit $code" >> $O/status.log
