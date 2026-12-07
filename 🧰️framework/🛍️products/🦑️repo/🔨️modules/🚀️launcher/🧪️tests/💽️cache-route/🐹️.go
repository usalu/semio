package launcher

import (
 "reflect"
 "testing"
)

func TestNonShallowCacheRoutesRemainBuildOwned(t *testing.T) {
 var rows []struct { ID string; Args []string; Shallow bool }
 readFixture(t, "🧰️framework/🛍️products/🦑️repo/🔨️modules/🚀️launcher/🧪️tests/💽️cache-route/🔣️.json", &rows)
 for _, row := range rows {
  if row.Shallow { continue }
  plan := PlanRouteWith([]string{"cache"}, row.Args)
  if plan.Kind != "build" || !reflect.DeepEqual(plan.Arguments, row.Args) { t.Fatalf("%s: %+v", row.ID, plan) }
 }
}
