Feature: Sampling a timeline into a snapshot
  A language-agnostic specification; the scipy and numpy oracle is in 🐍️.py and writes 🧫️fixtures/🎞️snapshot/🔣️.json.

  Scenario: The ball follows its keys
    Given 16 seeded ball tracks, half with velocities and half without
    When the track is sampled at its key times, between them and outside it
    Then keys with velocities give scipy's CubicHermiteSpline and keys without give numpy.interp to 1e-9
    And outside the track the end values hold

  Scenario: Yaw takes the shortest arc
    Given 40 seeded pairs of yaw angles and a fraction
    Then the interpolated yaw equals from + arctan2(sin(to - from), cos(to - from)) * fraction

  Scenario: Clips crossfade
    Given a player whose clip changes at a key with a blend time
    When the time is inside the blend
    Then the snapshot names the previous clip with a weight falling from 1 to 0

  Scenario: Contacts cut the trail and scrubbing is order independent
    Given two ball keys at one time
    Then the trail never crosses them
    And sampling times backwards equals sampling them forwards

  Scenario: Ball markings follow the world angular velocity
    Given a linearly changing spin axis followed by an instantaneous change at contact
    Then rotation is continuous across the contact and integrates the outgoing spin afterwards
    And a fresh seek, reverse seek and replay have the same orientation
    And reflecting the court reflects the rotation axis as an axial vector
