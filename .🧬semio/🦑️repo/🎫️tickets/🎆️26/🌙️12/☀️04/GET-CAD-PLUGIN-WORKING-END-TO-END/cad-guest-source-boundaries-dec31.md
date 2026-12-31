# CAD guest source boundary recheck, December 31

The managed admission on retained cut `631bba2bbd27` refused STEP geometry at 4,005 of 4,000 active lines. The previous warning roster came from run `20261231T160500741Z-48064-d176ni`. The table compares the native source parser's closure counts on that cut and the live tree with WASIp2 target cfg. It reproduces the previous counts for the listed units. It is a read-only source scan without compiling, and Cargo's exact feature cfg and generated source accounting still apply at the next managed admission.

| Source closure | Previous | Live | Remaining below policy |
| --- | ---: | ---: | ---: |
| CAD editor | 3,949 lines, 261,874 B | 3,949 lines, 261,874 B | 51 lines, 270 B |
| CAD interaction | 3,919 lines | 3,919 lines | 81 lines |
| OS channel | 3,991 lines, 241,720 B | 3,935 lines, 242,824 B | 65 lines |
| B-rep tessellation | 3,969 lines | 3,969 lines | 31 lines |
| B-rep blend | 3,900 lines | 3,900 lines | 100 lines |
| B-rep mesh I/O | 3,777 lines | 3,777 lines | 223 lines |
| glTF model snapshot | 3,961 lines, 243,375 B | 3,663 lines, 228,832 B | 337 lines |
| Plugin declaration surface | 3,618 lines, 261,430 B | 3,564 lines, 256,053 B | 6,091 B |
| Plugin instance app | 261,824 B | 261,824 B | 320 B |
| Framework tool-run | 3,826 lines | 3,910 lines | 90 lines |
| Replication history | 260,353 B | 260,353 B | 1,791 B |

The remaining observed warning packages stayed under the appropriate reproduced source boundaries. The DWG read-records library counted 4,540 lines in both trees and has an authored exact-unit limit of 5,248, explaining why the previous job produced only its byte warning. The CAD editor and plugin instance app have the least byte headroom. The tool-run closure was the notable increase among the warned units.

Counter runs `20261231T160728424Z-55683-k8cxmr` and `20261231T160815945Z-57714-dcvceb`. The audited source files were left untouched.
