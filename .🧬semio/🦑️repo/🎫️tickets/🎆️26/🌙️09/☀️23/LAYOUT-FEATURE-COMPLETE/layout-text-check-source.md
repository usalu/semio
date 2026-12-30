# Text preflight source projection

Starting an overset check previously cloned the entire document twice. It cleared linked assets from the comparison copy after allocating them, and the shaping copy kept them until the check finished. The two retained snapshots now copy the five fields used by text flow and style resolution. Linked image previews, data dictionaries and Drawing references outside those fields stay with the original document.

The compiled source witness instrumented three linked previews totaling 6 MiB and checked the retained field set independently in SQLite. The previous projection copied 12 MiB of preview data in `20261228T082259038Z-34261-fit86i`. The new projection copied zero preview bytes in `20261228T082321486Z-35297-aet5hu`. The repository fixture also checks the actual text result using the projected document. Its complete mounted run and release inclusion are pending.
