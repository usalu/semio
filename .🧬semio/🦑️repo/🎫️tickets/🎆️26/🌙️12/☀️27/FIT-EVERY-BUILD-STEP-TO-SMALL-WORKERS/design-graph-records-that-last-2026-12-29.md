# 🧱️ Graph records that last and are shared (design, 29 December, 22:40)

**In short:** today every machine computes the same projects again, because a finished project is stored so that few others can use it, and because it becomes stale for reasons that have nothing to do with it. Four changes, in this order. Nothing is built.

**Kurz auf Deutsch:** Jeder Rechner berechnet heute dieselben Projekte neu: Ergebnisse passen nur zu gleichartigen Abfragen, und sie veralten aus Gründen, die das Projekt nicht betreffen. Vier Änderungen, in dieser Reihenfolge.

## What we measured tonight
| | |
|---|---|
| Projects of the whole graph | 6,054 |
| Finished on the hub in its best round | 15 in about 20 minutes, 13 of them from the fleet |
| Stored old records on the hub | 2,493, none of 312 looked at would still hold |
| Lines a record checks | half of them more than about 800 fields of other files and 650 "is this file there" |
| Finished projects of our plan filed by the machines under their own key (remote-cache-exec) | 2,032 |

## The four changes
**1. One record in two parts.** A machine's selected read stores a project without the command inputs; the whole read asks for one with them. So they never share. Proposal: the project itself is one record that every kind of read uses, and the command inputs are a small second record beside it. *To be measured first:* what the command inputs cost per project, and whether anything in the project part depends on them.

**2. The package group by its content, not its folder.** Every record names the folder of the package group in `.cache/b/d/m/j/<group>/…/typescript`. Each renewal of the packages gives a new folder, and all records are stale although TypeScript 5.9.3 is the same. Proposal: name and version, and the checksum of the package.

**3. Only what a project really needs of other manifests.** The record already holds a narrow extract of a `Cargo.toml`: only the dependencies on our own projects. Versions, features, outside packages, comments and order do not count, so a landing that changes those makes nothing stale. The manifest that made most records stale (`🌱️value/🛬️decode/🧳️owned`, 269 of 306) really got a new dependency on 27 December, so the check was right to refuse. The question is one step further: a project far up the tree checks the manifests of ALL projects below it. If it checked only "the finished record of my direct dependency", one change would make the direct neighbours look, and most of them would find their own result unchanged. *To be proven first:* that a result depends on the lower ones only through the direct neighbours.

**4. No second look at what cannot hold.** The read began with 19 minutes of looking at more than 1,600 old records, all stale for the same reason. Proposal: when a version number differs, that is known from the name of the record, without opening it.

## Order and proof
| Step | Why here | Proof |
|---|---|---|
| 2 | smallest, and worth it before the next `package.json` change | same result with two package folders of the same versions; another version refused |
| 4 | small, saves 19 minutes per start | records of an older number are never opened |
| 1 | largest gain: the day's work of all machines fills the whole graph | a selected and a whole read of the same project give the same project part, for all kinds |
| 3 | deepest change, needs the most care | 200 projects: the same graph with both rules, before and after a change deep in the tree |

Every step changes how records are named, so each makes all records stale once. **Best: 1, 2 and 4 land together,** and right after them one whole read with the help of the fleet.

## Not solved by this
- On the hub the whole read has one worker, because memory is short. That worker was lost six times in one round; the reason is open.
- `fseventsd` holds more than 26 GB there.

## Addition, 23:10: the difference between the two kinds of read is constant (found by remote-cache-exec, by reading and recomputing)
The command inputs in the name of a record are not a content at all: the whole read puts in the checksum of a fixed recipe name, the selected read the checksum of "null", plus a fixed mark for "whole". The real contents come in later, project by project, through the closure references. So change 1 is smaller than described above: the project part can very probably carry one common name. Still to be proven, because the descriptions of 958 of 1,601 projects differ between the two kinds; start with the 643 equal ones, first those that are not native.

## Addition, 30 December, 00:05: size and room
- Measured on the hub: 2,498 stored projects take 204 MiB, about 84 KB each. The whole plan of 6,054 projects takes about 0.5 GiB. Agreed with remote-cache-exec as a proposal: a limit of 1 GiB of its own for the records of a listed plan, kept together with their contents.
- Announced names get a time beside them (remote-cache-exec). Then the read looks at the newest first.
- **Condition for everything:** room on the hub. On the evening of 29 December the store shrank to 3.8 GiB because the disk stood at its floor, and of 768 announced projects looked at only 4 could be fetched.
