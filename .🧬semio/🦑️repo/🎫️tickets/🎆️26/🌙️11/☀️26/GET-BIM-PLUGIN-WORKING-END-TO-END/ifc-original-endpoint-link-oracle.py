from itertools import product
import sqlite3

db = sqlite3.connect(":memory:")
db.execute("create table ends (rank integer primary key, butt integer)")
checked = 0
for count in range(2, 9):
    for prefs in product((False, True), repeat=count):
        db.execute("delete from ends")
        db.executemany("insert into ends values(?,?)", enumerate(prefs))
        for own, own_butts in enumerate(prefs):
            members = [rank for rank in range(count) if rank != own]
            through = min(range(count), key=lambda rank: (prefs[rank], rank))
            actual = []
            for other in members:
                if own_butts and own != through:
                    kind = "Butt" if other == through else None
                elif prefs[other]:
                    kind = "Through" if own == through else None
                else:
                    kind = "Miter"
                if kind:
                    actual.append((other, kind))
            actual.sort(key=lambda row: row[1] == "Through")
            expected = db.execute(
                """with ordered as (
                    select rank,butt,first_value(rank) over(order by butt,rank) as through
                    from ends
                ), role as (
                    select other.rank,
                       case
                         when (select count(*) from ends where butt)=0 then 'Miter'
                         when own.rank != own.through and own.butt then 'Butt'
                         when not other.butt then 'Miter'
                         else 'Through'
                       end as kind
                    from ordered own join ordered other on other.rank != own.rank
                    where own.rank = ? and (
                         (own.rank != own.through and own.butt and other.rank = own.through)
                         or ((not own.butt or own.rank = own.through) and (not other.butt or own.rank = own.through))
                    )
                ) select rank,kind from role order by kind='Through',rank""", (own,)
            ).fetchall()
            assert actual == expected, (prefs, own, actual, expected)
            checked += 1
print(f"{checked} ordered endpoint link rows agree with the SQLite reference")
