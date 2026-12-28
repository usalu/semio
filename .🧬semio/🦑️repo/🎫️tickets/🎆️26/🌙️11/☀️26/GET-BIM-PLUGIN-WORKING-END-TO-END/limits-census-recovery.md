# Limits and native image census recovery

Release 24's final source witness identified the missing limits judge. Its sibling references module was also missing. Both were restored with exclusive creation from matching `g1-server` and `g1-m02` bytes in `20261227T054942125Z-55533-c61ct6`: judge SHA-256 `b23809d591d23d36200bfaa3d628a1360dd1c92aa1c870a767a17fdbb2f87669`, references `96c685809837ccd17e7e2a2edebf213ad43646bfc695cddd09f3e9c4fcbc4647`.

The limits direct linkage (`20261227T055009358Z-56548-r9y2qi`) found no other limits-local missing source, but identified missing children in separately owned cache and artifact areas. Its native image detach census child was restored from matching `g1-server` and `g1-m02` bytes, SHA-256 `9916bb6a3d684f96299baea3f8c4117ca0c4b9b81737e13ea6766aa3789fdb05` (`20261227T055338422Z-61413-rz3706`).

The neutral limits verdict vectors matched an independent SQLite decision; reference discovery and census module import also passed in `20261227T060037866Z-72496-5hxd8s`. This was a deletion-free test: the system census was not invoked and no live image, cache, store or daemon was touched. Linkage remains subject to other owners' concurrent repairs and a later build.
