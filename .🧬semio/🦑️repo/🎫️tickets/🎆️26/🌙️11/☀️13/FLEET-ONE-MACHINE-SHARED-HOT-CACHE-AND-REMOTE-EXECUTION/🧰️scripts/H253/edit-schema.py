import sys,json
sys.path.insert(0,"/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION/🧰️scripts/H253")
import stage
rel="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗄️cas/🧬️schema/🔣️.json"
p=stage.seed(rel)
s=open(p,encoding="utf8").read()
if '"Admission"' in s:sys.exit("already")
adm='''    "Admission": {
      "$comment": "EN: How a store admits a write that does not fit: a write is refused only when the partition would fall below hardFloorShare of its hard reserve or when everything the last census (not older than censusMaximumMilliseconds) calls collectable is less than the shortfall; otherwise it is admitted and the collection starts at once. A usage figure older than usageMaximumMilliseconds is measured again. marginBasisPoints is the share of the cap in force within which `repo fleet status` reports a store as near its cap. The unit cache retirement runs on its own every retirement.intervalMilliseconds (checked every tickMilliseconds), at once when the store holds highWatermarkBasisPoints of its cap in force or the partition is within the margin of its reserve, and at most once per cooldownMilliseconds. DE: Wie ein Speicher ein Schreiben zulässt, das nicht passt: Ein Schreiben wird nur abgelehnt, wenn die Partition unter hardFloorShare ihrer harten Reserve fiele oder alles, was die letzte Zählung (nicht älter als censusMaximumMilliseconds) als sammelbar ausweist, kleiner als der Fehlbetrag ist; sonst wird es zugelassen und die Sammlung beginnt sofort. Eine Belegungsangabe, älter als usageMaximumMilliseconds, wird neu gemessen. marginBasisPoints ist der Anteil der wirksamen Grenze, innerhalb dessen `repo fleet status` einen Speicher als nahe an seiner Grenze meldet. Die Ausmusterung des Einheiten-Caches läuft von selbst alle retirement.intervalMilliseconds (geprüft alle tickMilliseconds), sofort bei highWatermarkBasisPoints der wirksamen Grenze oder wenn die Partition innerhalb der Spanne ihrer Reserve liegt, und höchstens einmal je cooldownMilliseconds.",
      "const": {
        "version": 1,
        "hardFloorShare": 0.5,
        "censusMaximumMilliseconds": 21600000,
        "usageMaximumMilliseconds": 900000,
        "marginBasisPoints": 500,
        "retirement": {
          "intervalMilliseconds": 600000,
          "cooldownMilliseconds": 60000,
          "tickMilliseconds": 15000,
          "highWatermarkBasisPoints": 9000
        }
      }
    },
'''
s=s.replace('    "Holder": {',adm+'    "Holder": {',1)
msgs='''        },
        "admittedEvicting": {
          "en": "The cache store is {shortfallGib} GiB over its limit ({usedGib} GiB of {capGib} GiB, {freeGib} GiB free, {reserveGib} GiB reserved): this write is admitted and the {evictableGib} GiB nobody references are collected now.",
          "de": "Der Cache-Speicher liegt {shortfallGib} GiB über seiner Grenze ({usedGib} GiB von {capGib} GiB, {freeGib} GiB frei, {reserveGib} GiB reserviert): dieses Schreiben wird zugelassen und die {evictableGib} GiB, auf die niemand verweist, werden jetzt gesammelt."
        },
        "retirementStarted": {
          "en": "Unit cache retirement started ({reason}): the host store holds {usedGib} GiB of {capGib} GiB cap in force, {freeGib} GiB free on the partition; {removed} of {scanned} entries retired.",
          "de": "Ausmusterung des Einheiten-Caches gestartet ({reason}): der Host-Speicher hält {usedGib} GiB von {capGib} GiB wirksamer Grenze, {freeGib} GiB frei auf der Partition; {removed} von {scanned} Einträgen ausgemustert."
        },
        "retirementReasonInterval": {"en": "scheduled", "de": "planmäßig"},
        "retirementReasonHighWatermark": {"en": "store at its high watermark", "de": "Speicher an der oberen Marke"},
        "retirementReasonReserve": {"en": "partition near its reserve", "de": "Partition nahe ihrer Reserve"}
      }
    },
    "Adoption": {'''
old='''        }
      }
    },
    "Adoption": {'''
assert old in s
s=s.replace(old,msgs,1)
open(p,"w",encoding="utf8").write(s)
json.loads(s)
print("ok")
