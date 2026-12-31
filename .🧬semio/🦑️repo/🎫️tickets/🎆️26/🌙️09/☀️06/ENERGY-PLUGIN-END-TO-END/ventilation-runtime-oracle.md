# EnergyPlus ventilation runtime reference

The [test](ventilation-runtime-oracle.py) runs the already installed pinned EnergyPlus 25.2.0-cf7368216c tool. It authors an independent insulated 3 m cube and simulates January 3 with the exact held Denver EPW SHA-256 `1d0402144460a26265555a18a9cdfe4f0f7d9b4f57d6194847af7959b518571f`. It applies both positive ventilation objects from the [neutral authored fixture](ventilation-authored-fixture.json). The cube is an independently authored reference model for the EnergyPlus test.

Both epJSON inputs converted to IDF and back through EnergyPlus. Every exact authored ventilation field survived in its corresponding object. The daily schedule matched all 24 hourly observations, and mass flow was finite and positive in all 13 scheduled hours and zero in the other 11 hours.

| Fixture inputs on the same cube | Active hours | Active mass flow | Fan electricity |
| --- | ---: | ---: | ---: |
| 0 Pa and efficiency 1 | 13 | 0.495394887–0.525115641 kg/s | 0 kWh |
| 300 Pa and efficiency 0.6 | 13 | 0.495394887–0.525115641 kg/s | 3.07515 kWh |

The 300 Pa case matches 236.55 W for each active hour. The strengthened run `20261230T065856945Z-82704-klcdx5` passed. The previous identical model inputs were also checked directly at `20261230T065831677Z-77344-6zd2tz`, including zero EnergyPlus warnings or severe errors for both simulations.

| Fixture variant | Source epJSON SHA-256 | Converted IDF SHA-256 | Round-trip epJSON SHA-256 |
| --- | --- | --- | --- |
| Zero fan | `65ef6da21f7d75b0f92e922c5efe6ece794f34269d3d201fefdfc9bf7f120b96` | `300f3913168d213cbb3b340bdab69f4de6ac34f9329a6296511e863faa44b785` | `2ab1fd7a3b46e13d7350c3b0e4907e9377b08aebdba0cb402015343085150d6f` |
| 300 Pa fan | `bcf8439da020fbef56750a043ef97402388eb1e29af87dab64ae61d3790a0fed` | `fedea5d3baf3875e334292e130b70d7261194c945f157c089a453d418f3bb2c6` | `027dd24d8368c2a6f9f3619a46c8c86b0bc7a273c996f9ff94adfe734154e72f` |

This establishes actual third-party parsing, conversion and one-day fan behavior for the two fixture objects. The exact BEM 650 and 950 assemblies, cross-solver heat and airflow parity, and live codec acceptance still need their own tests.

## Annual schedule and fan reference

The regenerated neutral enclosure runs 365 days in pinned EnergyPlus 25.2.0 with the held Denver TMY. Run `20261230T160504830Z-80715-lkm881` checked all 8,760 schedule, mass-flow, temperature and fan rows per input. The calendar has 4,745 occupied fan hours. Reference fan consumption is 0 kWh at zero pressure and 1,122.42975 kWh at 300 Pa and efficiency 0.6. Mass flow stays zero off schedule and is positive during all active hours. Both cases emitted the same three known psychrometric warnings and zero severe diagnostics. The check rejects unexpected warning categories, missing or nonfinite measurements and inconsistent schedules or fan energy. This is the independent neutral enclosure rather than execution of the BEM codec or annual BESTEST model.

The annual check with explicit finite mass-flow and temperature validation also passed in `20261230T161214492Z-99448-zcs9gw`. A separate detached BEM test now asserts the fan ledger and funded cancellation scope against the same authored zero and nonzero fan reference. [Native test scope](ventilation-annual-native-proof.md)
