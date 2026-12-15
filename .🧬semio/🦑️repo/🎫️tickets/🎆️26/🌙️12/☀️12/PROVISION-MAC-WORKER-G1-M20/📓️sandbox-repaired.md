# Native Adoption in a Synthetic Store

The fixture used a separate temporary Git repository and store under the ticket generated directory. The fleet and real checkout were not used as adoption targets. The fixture changed `example.txt` both locally and in its synthetic fleet, and added a local `companion.txt`. An independent store fold confirmed the fleet version before adoption. The dry run reported the conflict and the new companion.

Dry-run exit: 0. Adoption exit: 0. Synthetic fleet hash before: `4c76a4d73ff5202f781aa92a1da26f49236fa8eaf5cb14acfe7917742a15ffc5`; after: `4c76a4d73ff5202f781aa92a1da26f49236fa8eaf5cb14acfe7917742a15ffc5`.

Published synthetic paths: `.git/HEAD, .git/objects/1e/34f284980b6238be11fc17dcec61975df8a612, .git/objects/4b/9049d6a70d93a7af91b4f6b741b88ba1f1838a, .git/objects/a3/9211d1b46dc7fb014c4f9069bbcb6d35df8a97, .git/refs/heads/main, companion.txt`.

Synthetic adoption report: `{"conflicts":[{"fleet":"4c76a4d73ff5202f781aa92a1da26f49236fa8eaf5cb14acfe7917742a15ffc5","local":"c8197c8127ceb0605ea7d0819c2c31e4b61c595f821def0d0f27b97cad47fba9","lost":"lost/adopt-2026-12-13T07-52-39-124Z/conflict/example.txt","path":"example.txt","reason":"both-changed"}],"counts":{"conflict":1,"edit":0,"materialise":0,"nested":0,"publish":1,"same":0,"stale":0},"edited":[],"issues":[],"linearised":[],"nested":[],"originId":"g1-m20","pending":[],"published":["companion.txt"],"renamed":[],"stage":{"changed":0,"lost":"lost/adopt-2026-12-13T07-52-39-124Z/index","paths":[]},"stale":[],"stamp":"2026-12-13T07-52-39-124Z","version":1}`.
