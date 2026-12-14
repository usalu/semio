# self-reinstall hang, 22:59:52
32285 01:41:06 0.0% 0:05.44 /share/semio/repo/g/cd63247ce912c4ad6059bd8b73240ab72099de00fcd329611f9574b9b609d8de/repo run repo-mcp:install
 32362 01:41:03 0.0% 0:32.80 s/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚪️door/📜️script.ts repo run repo-mcp:install
  41294 01:35:44 0.3% 1:07.19 s c19858f16214ee10291d534626a1f74106e2acdaa0cc575865309139536c23fd --semio-role=door repo run repo-mcp:install
   20637 00:00 0.0% 0:00.01 (footprint)
   41482 01:35:36 0.0% 0:00.44 1d12f/bun /Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/🪓️termination/🧹️reaper/📜️script.ts 41294
   42550 01:34:46 2.2% 0:19.13 b.loader.js 678ff323a825e5aa13dda4cb995e1f020da8ebf0c4bbe19e1b305a77f0d2ba16 run repo-mcp:install --parallel=8
    43094 01:34:27 0.0% 0:02.34 nts/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚪️door/📜️script.ts repo run repo-mcp:build
     43157 01:34:23 0.0% 0:19.83 .js c19858f16214ee10291d534626a1f74106e2acdaa0cc575865309139536c23fd --semio-role=door repo run repo-mcp:build
      43411 01:34:06 0.0% 10:12.35 2ab.loader.js 678ff323a825e5aa13dda4cb995e1f020da8ebf0c4bbe19e1b305a77f0d2ba16 run repo-mcp:build --parallel=8
       43962 01:33:39 0.0% 0:02.75 1d12f/bun /Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/🪓️termination/🧹️reaper/📜️script.ts 43411
       78994 01:11:59 0.0% 0:03.71 059bd8b73240ab72099de00fcd329611f9574b9b609d8de/repo --hold-capacity-growth-v1 cjN9uQLPOCZa1iNDB5j5_g 2048 512
      43412 01:34:06 0.0% 0:00.46 1d12f/bun /Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/🪓️termination/🧹️reaper/📜️script.ts 43157
    43095 01:34:27 0.0% 0:00.45 1d12f/bun /Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/🪓️termination/🧹️reaper/📜️script.ts 42550
== sample 78994
Call graph:
    876 Thread_32047699   DispatchQueue_1: com.apple.main-thread  (serial)
    + 876 start  (in dyld) + 6652  [0x19240cd7c]
    +   876 main  (in repo) + 52  [0x1042b8628]
    +     876 _RNvNtCs5kLy9hLr5C6_3std2rt19lang_start_internal  (in repo) + 952  [0x10678ef98]
    +       876 _RNCINvNtCs5kLy9hLr5C6_3std2rt10lang_startNtNtB6_7process8ExitCodeE0CslVwOJlOrikf_4repo  (in repo) + 16  [0x1042acce8]
    +         876 _RINvNtNtCs5kLy9hLr5C6_3std3sys9backtrace28___rust_begin_short_backtraceFENtNtB6_7process8ExitCodeB19_ECslVwOJlOrikf_4repo  (in repo) + 12  [0x1042a09ec]
    +           876 _RNvCslVwOJlOrikf_4repo4main  (in repo) + 2416  [0x1042af6cc]
    +             876 _RNvCslVwOJlOrikf_4repo23dispatch_private_worker  (in repo) + 1376  [0x1042ae914]
    +               876 _RNvCs6PekD2vlg9u_37semio_framework_repo_capacity_command10try_worker  (in repo) + 1452  [0x104a890b4]
    +                 876 _RNvNtCs6PekD2vlg9u_37semio_framework_repo_capacity_command13scheduled_run19run_capacity_worker  (in repo) + 3068  [0x104aa2e7c]
    +                   876 _RINvNtCs5hDr6ScG1J2_38semio_framework_capacity_run_admission6growth5serveNCNvNtCs6PekD2vlg9u_37semio_framework_repo_capacity_command13scheduled_run19run_capacity_workers4_0EB1f_  (in repo) + 2556  [0x104a594a8]
    +                     876 _RNCINvNtCs5hDr6ScG1J2_38semio_framework_capacity_run_admission6growth5serveNCNvNtCs6PekD2vlg9u_37semio_framework_repo_capacity_command13scheduled_run19run_capacity_workers4_0Es9_0B1h_  (in repo) + 280  [0x104a7b634]
    +                       876 _RNvNtCs6PekD2vlg9u_37semio_framework_repo_capacity_command13scheduled_run5owned  (in repo) + 4864  [0x104aa5bd0]
    +                         876 _RNCINvNtCs5hDr6ScG1J2_38semio_framework_capacity_run_admission6growth5serveNCNvNtCs6PekD2vlg9u_37semio_framework_repo_capacity_command13scheduled_run19run_capacity_workers4_0Es8_0B1h_  (in repo) + 816  [0x104a7b164]
    +                           876 _RNvNtNtCs5kLy9hLr5C6_3std6thread9functions12park_timeout  (in repo) + 160  [0x106793400]
    +                             876 _dispatch_semaphore_wait_slow  (in libdispatch.dylib) + 76  [0x197462af0]
    +                               876 _dispatch_sema4_timedwait  (in libdispatch.dylib) + 64  [0x19749635c]
    +                                 876 semaphore_timedwait_trap  (in libsystem_kernel.dylib) + 8  [0x19249bbb4]
    876 Thread_32047701: capacity-growth-release
      876 thread_start  (in libsystem_pthread.dylib) + 8  [0x1924dbcd0]
        876 _pthread_start  (in libsystem_pthread.dylib) + 136  [0x1924e0ce4]
          876 _RNvNvMs0_NtNtNtCs5kLy9hLr5C6_3std3sys6thread4unixNtB7_6Thread3new12thread_start  (in repo) + 384  [0x1067993dc]
            876 _RNSNvYNCINvNtNtCs5kLy9hLr5C6_3std6thread9lifecycle15spawn_uncheckedNCINvNtCs5hDr6ScG1J2_38semio_framework_capacity_run_admission6growth5serveNCNvNtCs6PekD2vlg9u_37semio_framework_repo_capacity_command13scheduled_run19run_capacity_workers4_0Es5_0uEs_0INtNtNtCslMrVTRHhvCc_4core3ops8function6FnOnceuE9call_once6vtableB2l_  (in repo) + 88  [0x104a87968]
              876 _RINvNtNtCs5kLy9hLr5C6_3std3sys9backtrace28___rust_begin_short_backtraceNCINvNtCs5hDr6ScG1J2_38semio_framework_capacity_run_admission6growth5serveNCNvNtCs6PekD2vlg9u_37semio_framework_repo_capacity_command13scheduled_run19run_capacity_workers4_0Es5_0uEB2p_  (in repo) + 136  [0x104a68b1c]
                876 _RNvXs3_NtNtNtCs5kLy9hLr5C6_3std2io8buffered9bufreaderINtB5_9BufReaderNtNtB9_5stdio8StdinRawENtNtNtCsiFJvyU1Cakv_5alloc2io4read4Read4readBb_  (in repo) + 204  [0x10679c708]
                  876 read  (in libsystem_kernel.dylib) + 8  [0x19249c910]

Total number in stack (recursive counted multiple, when >=5):
== files 78994
FD TYPE NAME
cwd DIR /Users/ueli/Documents/semio
0u unix ->0x9fc33fd3615a6b24
1u unix ->0x65226ab81b226d04
2u unix ->0xb8c673ef5b6686dc
3r DIR /Users/ueli/Library/Caches/semio/host-capacity
4u REG /Users/ueli/.local/share/semio/repo/g/cd63247ce912c4ad6059bd8b73240ab72099de00fcd329611f9574b9b609d8de/holds/78994
5r DIR /Users/ueli/Library/Caches/semio/host-capacity/grants
== sample 43411
Call graph:
    852 Thread_31792246   DispatchQueue_1: com.apple.main-thread  (serial)
    + 852 start  (in dyld) + 6652  [0x19240cd7c]
    +   852 ???  (in bun)  load address 0x104694000 + 0x468c  [0x10469868c]
    +     852 ???  (in bun)  load address 0x104694000 + 0x54f0  [0x1046994f0]
    +       852 ???  (in bun)  load address 0x104694000 + 0xae88  [0x10469ee88]
    +         852 ???  (in bun)  load address 0x104694000 + 0xea78  [0x1046a2a78]
    +           852 ???  (in bun)  load address 0x104694000 + 0x26dedc  [0x104901edc]
    +             852 ???  (in bun)  load address 0x104694000 + 0x27664  [0x1046bb664]
    +               852 ???  (in bun)  load address 0x104694000 + 0x15c4a8  [0x1047f04a8]
    +                 852 ???  (in bun)  load address 0x104694000 + 0x5e28b4  [0x104c768b4]
    +                   849 ???  (in bun)  load address 0x104694000 + 0x33cb64  [0x1049d0b64]
    +                   ! 849 ???  (in bun)  load address 0x104694000 + 0x33e410  [0x1049d2410]
    +                   !   849 kevent64  (in libsystem_kernel.dylib) + 8  [0x1924a7c20]
    +                   2 ???  (in bun)  load address 0x104694000 + 0x33c9d8  [0x1049d09d8]
    +                   ! 2 ???  (in bun)  load address 0x104694000 + 0x2f0380  [0x104984380]
    +                   !   2 ???  (in bun)  load address 0x104694000 + 0x2f9b18  [0x10498db18]
    +                   !     2 ???  (in bun)  load address 0x104694000 + 0x2fa3c4  [0x10498e3c4]
    +                   !       2 ???  (in bun)  load address 0x104694000 + 0x2f0558  [0x104984558]
    +                   !         1 ???  (in bun)  load address 0x104694000 + 0x2fa56c  [0x10498e56c]
    +                   !         : 1 ???  (in bun)  load address 0x104694000 + 0x3007d8  [0x1049947d8]
    +                   !         :   1 ???  (in bun)  load address 0x104694000 + 0x300b78  [0x104994b78]
    +                   !         :     1 ???  (in bun)  load address 0x104694000 + 0x3128c4  [0x1049a68c4]
    +                   !         :       1 ???  (in bun)  load address 0x104694000 + 0x310d74  [0x1049a4d74]
    +                   !         :         1 ???  (in bun)  load address 0x104694000 + 0x31119c  [0x1049a519c]
    +                   !         1 ???  (in bun)  load address 0x104694000 + 0x2fa750  [0x10498e750]
    +                   !           1 ???  (in bun)  load address 0x104694000 + 0x2f0700  [0x104984700]
    +                   !             1 ???  (in bun)  load address 0x104694000 + 0x32f1c0  [0x1049c31c0]
    +                   !               1 syscall_thread_switch  (in libsystem_kernel.dylib) + 8  [0x19249bc8c]
    +                   1 ???  (in bun)  load address 0x104694000 + 0x33cb48  [0x1049d0b48]
    +                     1 ???  (in bun)  load address 0x104694000 + 0x340d34  [0x1049d4d34]
    852 Thread_31792249: Bun Pool 0
    + 852 thread_start  (in libsystem_pthread.dylib) + 8  [0x1924dbcd0]
    +   852 _pthread_start  (in libsystem_pthread.dylib) + 136  [0x1924e0ce4]
    +     852 ???  (in bun)  load address 0x104694000 + 0x336e38  [0x1049cae38]
    +       852 ???  (in bun)  load address 0x104694000 + 0x3c1f88  [0x104a55f88]
    +         852 ???  (in bun)  load address 0x104694000 + 0x3c23c8  [0x104a563c8]
    +           852 ???  (in bun)  load address 0x104694000 + 0x3c2f50  [0x104a56f50]
    +             852 ???  (in bun)  load address 0x104694000 + 0x3c501c  [0x104a5901c]
    +               852 ???  (in bun)  load address 0x104694000 + 0x3c50d0  [0x104a590d0]
    +                 852 __ulock_wait2  (in libsystem_kernel.dylib) + 8  [0x1924a9d9c]
    852 Thread_31792250: Bun Pool 1
    + 852 thread_start  (in libsystem_pthread.dylib) + 8  [0x1924dbcd0]
    +   852 _pthread_start  (in libsystem_pthread.dylib) + 136  [0x1924e0ce4]
    +     852 ???  (in bun)  load address 0x104694000 + 0x336e38  [0x1049cae38]
    +       852 ???  (in bun)  load address 0x104694000 + 0x3c1f88  [0x104a55f88]
    +         852 ???  (in bun)  load address 0x104694000 + 0x3c23c8  [0x104a563c8]
    +           852 ???  (in bun)  load address 0x104694000 + 0x3c2f50  [0x104a56f50]
    +             852 ???  (in bun)  load address 0x104694000 + 0x3c501c  [0x104a5901c]
    +               852 ???  (in bun)  load address 0x104694000 + 0x3c50d0  [0x104a590d0]
    +                 852 __ulock_wait2  (in libsystem_kernel.dylib) + 8  [0x1924a9d9c]
    852 Thread_31792251: Bun Pool 2
    + 852 thread_start  (in libsystem_pthread.dylib) + 8  [0x1924dbcd0]
    +   852 _pthread_start  (in libsystem_pthread.dylib) + 136  [0x1924e0ce4]
    +     852 ???  (in bun)  load address 0x104694000 + 0x336e38  [0x1049cae38]
    +       852 ???  (in bun)  load address 0x104694000 + 0x3c1f88  [0x104a55f88]
    +         852 ???  (in bun)  load address 0x104694000 + 0x3c23c8  [0x104a563c8]
    +           852 ???  (in bun)  load address 0x104694000 + 0x3c2f50  [0x104a56f50]
    +             852 ???  (in bun)  load address 0x104694000 + 0x3c501c  [0x104a5901c]
    +               852 ???  (in bun)  load address 0x104694000 + 0x3c50d0  [0x104a590d0]
== files 43411
FD TYPE NAME
cwd DIR /Users/ueli/Documents/semio
0r CHR /dev/null
1u unix ->0xfd9614116e67b861
2u unix ->0xf3227ddfc1361484
3u unix ->(none)
4u KQUEUE state=0x12
5u unix ->0xfd9614116e67b861
6u unix ->0xf3227ddfc1361484
7u KQUEUE state=0x10
8u KQUEUE state=0x12
9u KQUEUE state=0x12
10u unix ->0xc0c49614dd33224a
59u unix ->0xcfa7f35e1d6cea88
60u unix ->0xc9330c4dd2cbf5bb
62u unix ->0xacd5c908328ecfb4
== sample 43157
Call graph:
    866 Thread_31789437   DispatchQueue_1: com.apple.main-thread  (serial)
    + 866 start  (in dyld) + 6652  [0x19240cd7c]
    +   866 ???  (in bun)  load address 0x102908000 + 0x468c  [0x10290c68c]
    +     866 ???  (in bun)  load address 0x102908000 + 0x54f0  [0x10290d4f0]
    +       866 ???  (in bun)  load address 0x102908000 + 0xae88  [0x102912e88]
    +         866 ???  (in bun)  load address 0x102908000 + 0xea78  [0x102916a78]
    +           866 ???  (in bun)  load address 0x102908000 + 0x26dedc  [0x102b75edc]
    +             866 ???  (in bun)  load address 0x102908000 + 0x27664  [0x10292f664]
    +               866 ???  (in bun)  load address 0x102908000 + 0x15c1fc  [0x102a641fc]
    +                 866 ???  (in bun)  load address 0x102908000 + 0x15cfd8  [0x102a64fd8]
    +                   866 ???  (in bun)  load address 0x102908000 + 0x178840  [0x102a80840]
    +                     866 ???  (in bun)  load address 0x102908000 + 0x3397bc  [0x102c417bc]
    +                       856 ???  (in bun)  load address 0x102908000 + 0x33cb64  [0x102c44b64]
    +                       ! 856 ???  (in bun)  load address 0x102908000 + 0x33e410  [0x102c46410]
    +                       !   856 kevent64  (in libsystem_kernel.dylib) + 8  [0x1924a7c20]
    +                       8 ???  (in bun)  load address 0x102908000 + 0x33c9d8  [0x102c449d8]
    +                       ! 8 ???  (in bun)  load address 0x102908000 + 0x2f0380  [0x102bf8380]
    +                       !   8 ???  (in bun)  load address 0x102908000 + 0x2f9b18  [0x102c01b18]
    +                       !     8 ???  (in bun)  load address 0x102908000 + 0x2fa3c4  [0x102c023c4]
    +                       !       8 ???  (in bun)  load address 0x102908000 + 0x2f04cc  [0x102bf84cc]
    +                       !         6 ???  (in bun)  load address 0x102908000 + 0x3238f4  [0x102c2b8f4]
    +                       !         : 2 ???  (in bun)  load address 0x102908000 + 0x3270fc  [0x102c2f0fc]
    +                       !         : | 2 ???  (in bun)  load address 0x102908000 + 0x32dae4  [0x102c35ae4]
    +                       !         : 2 ???  (in bun)  load address 0x102908000 + 0x3264d4  [0x102c2e4d4]
    +                       !         : 2 ???  (in bun)  load address 0x102908000 + 0x3264e8  [0x102c2e4e8]
    +                       !         2 ???  (in bun)  load address 0x102908000 + 0x324ccc  [0x102c2cccc]
    +                       !           1 ???  (in bun)  load address 0x102908000 + 0x2f0700  [0x102bf8700]
    +                       !           | 1 ???  (in bun)  load address 0x102908000 + 0x32f1c0  [0x102c371c0]
    +                       !           |   1 syscall_thread_switch  (in libsystem_kernel.dylib) + 8  [0x19249bc8c]
    +                       !           1 ???  (in bun)  load address 0x102908000 + 0x2f0720  [0x102bf8720]
    +                       !             1 ???  (in bun)  load address 0x102908000 + 0xfda6c  [0x102a05a6c]
    +                       2 ???  (in bun)  load address 0x102908000 + 0x33cb48  [0x102c44b48]
    +                         2 ???  (in bun)  load address 0x102908000 + 0x33e7a8  [0x102c467a8]
    +                           1 ???  (in bun)  load address 0x102908000 + 0x33fd34  [0x102c47d34]
    +                           1 ???  (in bun)  load address 0x102908000 + 0x33fd84  [0x102c47d84]
    866 Thread_31789439: Bun Pool 0
    + 866 thread_start  (in libsystem_pthread.dylib) + 8  [0x1924dbcd0]
    +   866 _pthread_start  (in libsystem_pthread.dylib) + 136  [0x1924e0ce4]
    +     866 ???  (in bun)  load address 0x102908000 + 0x336e38  [0x102c3ee38]
    +       866 ???  (in bun)  load address 0x102908000 + 0x3c1f88  [0x102cc9f88]
    +         866 ???  (in bun)  load address 0x102908000 + 0x3c23c8  [0x102cca3c8]
    +           866 ???  (in bun)  load address 0x102908000 + 0x3c2f50  [0x102ccaf50]
    +             866 ???  (in bun)  load address 0x102908000 + 0x3c501c  [0x102ccd01c]
    +               866 ???  (in bun)  load address 0x102908000 + 0x3c50d0  [0x102ccd0d0]
    +                 866 __ulock_wait2  (in libsystem_kernel.dylib) + 8  [0x1924a9d9c]
    866 Thread_31789440: Bun Pool 1
    + 866 thread_start  (in libsystem_pthread.dylib) + 8  [0x1924dbcd0]
    +   866 _pthread_start  (in libsystem_pthread.dylib) + 136  [0x1924e0ce4]
    +     866 ???  (in bun)  load address 0x102908000 + 0x336e38  [0x102c3ee38]
    +       866 ???  (in bun)  load address 0x102908000 + 0x3c1f88  [0x102cc9f88]
    +         866 ???  (in bun)  load address 0x102908000 + 0x3c23c8  [0x102cca3c8]
    +           866 ???  (in bun)  load address 0x102908000 + 0x3c2f50  [0x102ccaf50]
    +             866 ???  (in bun)  load address 0x102908000 + 0x3c501c  [0x102ccd01c]
    +               866 ???  (in bun)  load address 0x102908000 + 0x3c50d0  [0x102ccd0d0]
    +                 866 __ulock_wait2  (in libsystem_kernel.dylib) + 8  [0x1924a9d9c]
    866 Thread_31789441: Bun Pool 2
    + 866 thread_start  (in libsystem_pthread.dylib) + 8  [0x1924dbcd0]
    +   866 _pthread_start  (in libsystem_pthread.dylib) + 136  [0x1924e0ce4]
    +     866 ???  (in bun)  load address 0x102908000 + 0x336e38  [0x102c3ee38]
== files 43157
FD TYPE NAME
cwd DIR /Users/ueli/Documents/semio
0r CHR /dev/null
1u unix ->0x1bbcaf77ab171653
2u unix ->0xbfbf4e430b179e20
3r REG /Users/ueli/Documents/semio/.\xf0\x9f\xa7\xacsemio/\xf0\x9f\xa6\x91\xef\xb8\x8frepo/\xe2\x9a\xa1\xef\xb8\x8fcache/implementation/f4f42a1b35aea802/c19858f16214ee10291d534626a1f74106e2acdaa0cc575865309139536c23fd.json
4u unix ->0x8307194b69ad7985
5u KQUEUE state=0x12
6u unix ->0x1bbcaf77ab171653
7u unix ->0xbfbf4e430b179e20
8u KQUEUE state=0x10
9u unix ->0xf0591679a95d028d
11u unix ->0xb40dd5cf903ef5fc
12u unix ->0xdd70c31b6fba56e7
