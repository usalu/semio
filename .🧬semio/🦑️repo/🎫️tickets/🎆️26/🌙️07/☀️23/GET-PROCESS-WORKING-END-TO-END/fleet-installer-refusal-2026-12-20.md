# Fleet Installer Refusal

The 09:04 Fleet request carried an 8.3-second-old replica cut and stopped in Hub locked Cargo metadata with status 2 because the installed repo contract or schema differs from checkout. No worker placement occurred. The launcher reported a background reinstall.

At 10:10 local time reinstall-progress.json named PID 13300 and reported waitingForCapacity false with a fresh progress timestamp. Fleet status showed active repository build process 14251 and no scheduler queue. The reinstall.log named by the refusal was last modified December 17, so its native-decoding-retirement E0433 failure is historical and cannot diagnose the current install. reinstall-last.json reports a separate failed attempt at 09:21.

The smallest supported next action is to let the current owned reinstall settle, then retry the same Fleet request with a fresh requester cut and observe its actual metadata result. No evidence establishes that another launcher can safely bypass the contract check or that the in-progress installer has published a matching generation. No processes were interrupted.
