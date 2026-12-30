# 📏 Audit agreement: single-family house staffage

Read-only measurement by `audit-agreement.py` (stdlib only) over the `asset` block of each house's asset file in the catalog. Every figure is computed from the files.

## 1. Storey levels against stairs

| house | stair | storeys | level diff m | risers x rise m | delta mm | rise m | going m | 2R+G m | verdict |
|---|---|---|---|---|---|---|---|---|---|
| corner-football-house | main-stair | ground-floor to upper-floor | 3.2500 | 3.2509 | 0.9 | 0.1711 | 0.29 | 0.6322 | ok |
| courtyard-pool-house | cellar-stair | cellar to ground-floor | 3.0000 | 3.0005 | 0.5 | 0.1765 | 0.28 | 0.6330 | ok |
| garden-veranda-house | single storey, no stair needed | - | - | - | - | - | - | - | n/a |
| hillside-badminton-house | stair-cellar | cellar to ground-floor | 3.0000 | 3.0006 | 0.6 | 0.1667 | 0.28 | 0.6134 | ok |
| hillside-badminton-house | stair-ground | ground-floor to upper-floor | 3.0000 | 3.0006 | 0.6 | 0.1667 | 0.28 | 0.6134 | ok |
| hillside-badminton-house | stair-upper | upper-floor to top-floor | 3.0000 | 3.0006 | 0.6 | 0.1667 | 0.28 | 0.6134 | ok |
| slope-cantilever-house | stair-cellar | cellar to ground-floor | 3.2000 | 3.2004 | 0.4 | 0.1778 | 0.27 | 0.6256 | ok |
| slope-cantilever-house | stair-upper | ground-floor to upper-floor | 3.2000 | 3.2004 | 0.4 | 0.1778 | 0.27 | 0.6256 | ok |
| stacked-box-house | stair-cellar | cellar to ground-floor | 2.9000 | 2.9002 | 0.2 | 0.1706 | 0.28 | 0.6212 | ok |
| stacked-box-house | stair-ground-floor | ground-floor to middle-floor | 3.1000 | 3.0996 | 0.4 | 0.1722 | 0.28 | 0.6244 | ok |
| stacked-box-house | stair-middle-floor | middle-floor to top-floor | 3.1000 | 3.0996 | 0.4 | 0.1722 | 0.28 | 0.6244 | ok |
| street-court-house | stair-ground | ground-floor to first-floor | 3.1000 | 3.0996 | 0.4 | 0.1722 | 0.28 | 0.6244 | ok |
| street-court-house | stair-first | first-floor to second-floor | 3.1000 | 3.0996 | 0.4 | 0.1722 | 0.28 | 0.6244 | ok |
| twin-cantilever-house | main-stair | ground-floor to upper-floor | 3.1000 | 3.0996 | 0.4 | 0.1722 | 0.28 | 0.6244 | ok |

## 2. Required drawings and title lengths

### corner-football-house

| scale | floor plans | roof plans | sections | elevations | site plans | all drawings | verdict |
|---|---|---|---|---|---|---|---|
| 50 | 2 (storeys 2) | 1 | 3 | 4 | - | 10 | ok |
| 100 | 2 (storeys 2) | 1 | 3 | 4 | - | 10 | ok |
| 200 | 2 (storeys 2) | 1 | 3 | 4 | - | 10 | ok |
| 500 | 2 (info) | 0 | 1 | 4 | 1 | 8 | ok |

Longest drawing title: 24 characters. Titles over 28: 0.

### courtyard-pool-house

| scale | floor plans | roof plans | sections | elevations | site plans | all drawings | verdict |
|---|---|---|---|---|---|---|---|
| 50 | 2 (storeys 2) | 1 | 4 | 4 | - | 11 | ok |
| 100 | 2 (storeys 2) | 1 | 4 | 4 | - | 11 | ok |
| 200 | 2 (storeys 2) | 1 | 4 | 4 | - | 11 | ok |
| 500 | 2 (info) | 0 | 1 | 4 | 1 | 8 | ok |

Longest drawing title: 27 characters. Titles over 28: 0.

### garden-veranda-house

| scale | floor plans | roof plans | sections | elevations | site plans | all drawings | verdict |
|---|---|---|---|---|---|---|---|
| 50 | 1 (storeys 1) | 1 | 4 | 4 | - | 10 | ok |
| 100 | 1 (storeys 1) | 1 | 4 | 4 | - | 10 | ok |
| 200 | 1 (storeys 1) | 1 | 4 | 4 | - | 10 | ok |
| 500 | 1 (info) | 0 | 1 | 4 | 1 | 7 | ok |

Longest drawing title: 24 characters. Titles over 28: 0.

### hillside-badminton-house

| scale | floor plans | roof plans | sections | elevations | site plans | all drawings | verdict |
|---|---|---|---|---|---|---|---|
| 50 | 4 (storeys 4) | 1 | 3 | 4 | - | 12 | ok |
| 100 | 4 (storeys 4) | 1 | 3 | 4 | - | 12 | ok |
| 200 | 4 (storeys 4) | 1 | 3 | 4 | - | 12 | ok |
| 500 | 4 (info) | 0 | 1 | 4 | 1 | 10 | ok |

Longest drawing title: 26 characters. Titles over 28: 0.

### slope-cantilever-house

| scale | floor plans | roof plans | sections | elevations | site plans | all drawings | verdict |
|---|---|---|---|---|---|---|---|
| 50 | 3 (storeys 3) | 1 | 3 | 4 | - | 11 | ok |
| 100 | 3 (storeys 3) | 1 | 3 | 4 | - | 11 | ok |
| 200 | 3 (storeys 3) | 1 | 3 | 4 | - | 11 | ok |
| 500 | 3 (info) | 0 | 1 | 4 | 1 | 9 | ok |

Longest drawing title: 24 characters. Titles over 28: 0.

### stacked-box-house

| scale | floor plans | roof plans | sections | elevations | site plans | all drawings | verdict |
|---|---|---|---|---|---|---|---|
| 50 | 4 (storeys 4) | 1 | 2 | 4 | - | 11 | ok |
| 100 | 4 (storeys 4) | 1 | 2 | 4 | - | 11 | ok |
| 200 | 4 (storeys 4) | 1 | 2 | 4 | - | 11 | ok |
| 500 | 4 (info) | 0 | 2 | 4 | 1 | 11 | ok |

Longest drawing title: 27 characters. Titles over 28: 0.

### street-court-house

| scale | floor plans | roof plans | sections | elevations | site plans | all drawings | verdict |
|---|---|---|---|---|---|---|---|
| 50 | 3 (storeys 3) | 1 | 3 | 4 | - | 11 | ok |
| 100 | 3 (storeys 3) | 1 | 3 | 4 | - | 11 | ok |
| 200 | 3 (storeys 3) | 1 | 3 | 4 | - | 11 | ok |
| 500 | 3 (info) | 0 | 1 | 4 | 1 | 9 | ok |

Longest drawing title: 25 characters. Titles over 28: 0.

### twin-cantilever-house

| scale | floor plans | roof plans | sections | elevations | site plans | all drawings | verdict |
|---|---|---|---|---|---|---|---|
| 50 | 2 (storeys 2) | 1 | 3 | 4 | - | 10 | ok |
| 100 | 2 (storeys 2) | 1 | 3 | 4 | - | 10 | ok |
| 200 | 2 (storeys 2) | 1 | 3 | 4 | - | 10 | ok |
| 500 | 2 (info) | 0 | 1 | 4 | 1 | 8 | ok |

Longest drawing title: 24 characters. Titles over 28: 0.

## 3. Materials and colours

Materials without colour: 0.

| material id | colour | houses |
|---|---|---|
| door | #f1efe9 | corner-football-house |
| door | #b88a5b | street-court-house |
| fabric | #d9d4c8 | hillside-badminton-house |
| fabric | #d8d2c4 | stacked-box-house |
| glass | #9fc3cc | corner-football-house, courtyard-pool-house, garden-veranda-house, hillside-badminton-house, slope-cantilever-house, street-court-house, twin-cantilever-house |
| glass | #b5d6d8 | stacked-box-house |
| pipe-steel | #f0ca00 | garden-veranda-house |
| pipe-steel | #2271b3 | street-court-house |
| textile | #d9d4c7 | courtyard-pool-house |
| textile | #ebe8e1 | garden-veranda-house |

Material ids with differing colours: 5.

## 4. Mass per gross floor area

| house | massKg | grossFloorAreaM2 | kg per m2 | verdict |
|---|---|---|---|---|
| corner-football-house | 1309092.6 | 604.00 | 2167.4 | ok |
| courtyard-pool-house | 1155784.1 | 434.00 | 2663.1 | ok |
| garden-veranda-house | 710066.0 | 204.10 | 3479.0 | ok |
| hillside-badminton-house | 929187.0 | 495.00 | 1877.1 | ok |
| slope-cantilever-house | 629870.1 | 276.00 | 2282.1 | ok |
| stacked-box-house | 965847.1 | 413.10 | 2338.0 | ok |
| street-court-house | 922230.1 | 540.00 | 1707.8 | ok |
| twin-cantilever-house | 659847.8 | 303.00 | 2177.7 | ok |

## 5. Bedrooms, bathrooms and openings

### 5a. Storeys with a bedroom

| house | storey | bedrooms | non-ensuite bathrooms | ensuite bathrooms | verdict |
|---|---|---|---|---|---|
| corner-football-house | upper-floor | child-1, child-2, child-3, master | bath | master-bath | ok |
| courtyard-pool-house | ground-floor | child-1, child-2, master | bath | master-bath | ok |
| garden-veranda-house | ground-floor | child-1, child-2, master | bath | master-bath | ok |
| hillside-badminton-house | ground-floor | child-room | bath | - | ok |
| hillside-badminton-house | upper-floor | master-bedroom, child-room | bath | master-bath | ok |
| slope-cantilever-house | upper-floor | child-1, child-2, master | bath | master-bath | ok |
| stacked-box-house | middle-floor | child-1, child-2 | bath, shower | - | ok |
| stacked-box-house | top-floor | master | top-bath | - | ok |
| street-court-house | first-floor | bedroom-1, bedroom-2, bedroom-3, bedroom-4 | bath, shower | - | ok |
| street-court-house | second-floor | main-bedroom | shower | bath | ok |
| twin-cantilever-house | upper-floor | child-1, child-2, master-bedroom | bathroom | master-bath | ok |

### 5b. Rooms of use living, dining, kitchen, bedroom, study

| house | storey | room | use | direct outside opening | passage to such room | lenient window count | verdict |
|---|---|---|---|---|---|---|---|
| corner-football-house | ground-floor | kitchen | kitchen | yes | dining | yes | ok |
| corner-football-house | ground-floor | dining | dining | yes | kitchen | yes | ok |
| corner-football-house | ground-floor | living | living | yes | dining | yes | ok |
| corner-football-house | ground-floor | office | study | yes | - | yes | ok |
| corner-football-house | upper-floor | child-1 | bedroom | yes | - | yes | ok |
| corner-football-house | upper-floor | child-2 | bedroom | no | - | yes | no opening or passage |
| corner-football-house | upper-floor | child-3 | bedroom | yes | - | yes | ok |
| corner-football-house | upper-floor | master | bedroom | yes | - | yes | ok |
| courtyard-pool-house | ground-floor | kitchen | kitchen | yes | dining | yes | ok |
| courtyard-pool-house | ground-floor | dining | dining | yes | kitchen | yes | ok |
| courtyard-pool-house | ground-floor | living | living | yes | dining | yes | ok |
| courtyard-pool-house | ground-floor | child-1 | bedroom | yes | - | yes | ok |
| courtyard-pool-house | ground-floor | child-2 | bedroom | yes | - | yes | ok |
| courtyard-pool-house | ground-floor | master | bedroom | yes | - | yes | ok |
| courtyard-pool-house | ground-floor | study | study | yes | - | yes | ok |
| garden-veranda-house | ground-floor | study | study | yes | - | yes | ok |
| garden-veranda-house | ground-floor | kitchen | kitchen | no | - | yes | no opening or passage |
| garden-veranda-house | ground-floor | dining | dining | no | living | no | ok |
| garden-veranda-house | ground-floor | living | living | yes | - | yes | ok |
| garden-veranda-house | ground-floor | child-1 | bedroom | yes | - | yes | ok |
| garden-veranda-house | ground-floor | child-2 | bedroom | yes | - | yes | ok |
| garden-veranda-house | ground-floor | master | bedroom | yes | - | yes | ok |
| hillside-badminton-house | ground-floor | child-room | bedroom | no | - | yes | no opening or passage |
| hillside-badminton-house | upper-floor | master-bedroom | bedroom | yes | - | yes | ok |
| hillside-badminton-house | upper-floor | child-room | bedroom | yes | - | yes | ok |
| hillside-badminton-house | top-floor | living | living | yes | kitchen | yes | ok |
| hillside-badminton-house | top-floor | kitchen | kitchen | yes | living | yes | ok |
| hillside-badminton-house | top-floor | dining | dining | yes | living | yes | ok |
| slope-cantilever-house | ground-floor | kitchen | kitchen | no | dining | no | ok |
| slope-cantilever-house | ground-floor | dining | dining | yes | living | yes | ok |
| slope-cantilever-house | ground-floor | living | living | yes | dining | yes | ok |
| slope-cantilever-house | upper-floor | child-1 | bedroom | yes | - | yes | ok |
| slope-cantilever-house | upper-floor | child-2 | bedroom | yes | - | yes | ok |
| slope-cantilever-house | upper-floor | master | bedroom | yes | - | yes | ok |
| stacked-box-house | ground-floor | kitchen | kitchen | yes | dining | yes | ok |
| stacked-box-house | ground-floor | dining | dining | yes | kitchen | yes | ok |
| stacked-box-house | ground-floor | living | living | yes | dining | yes | ok |
| stacked-box-house | middle-floor | child-1 | bedroom | yes | - | yes | ok |
| stacked-box-house | middle-floor | child-2 | bedroom | yes | - | yes | ok |
| stacked-box-house | top-floor | master | bedroom | yes | - | yes | ok |
| street-court-house | ground-floor | living | living | yes | dining | yes | ok |
| street-court-house | ground-floor | dining | dining | yes | living | yes | ok |
| street-court-house | ground-floor | kitchen | kitchen | yes | dining | yes | ok |
| street-court-house | first-floor | bedroom-1 | bedroom | yes | - | yes | ok |
| street-court-house | first-floor | bedroom-2 | bedroom | yes | - | yes | ok |
| street-court-house | first-floor | bedroom-3 | bedroom | yes | - | yes | ok |
| street-court-house | first-floor | bedroom-4 | bedroom | yes | - | yes | ok |
| street-court-house | second-floor | study | study | yes | - | yes | ok |
| street-court-house | second-floor | main-bedroom | bedroom | yes | - | yes | ok |
| twin-cantilever-house | ground-floor | dining | dining | yes | kitchen | yes | ok |
| twin-cantilever-house | ground-floor | kitchen | kitchen | yes | dining | yes | ok |
| twin-cantilever-house | ground-floor | living | living | yes | dining | yes | ok |
| twin-cantilever-house | upper-floor | child-1 | bedroom | yes | - | yes | ok |
| twin-cantilever-house | upper-floor | child-2 | bedroom | yes | - | yes | ok |
| twin-cantilever-house | upper-floor | study | study | no | - | no | no opening or passage |
| twin-cantilever-house | upper-floor | master-bedroom | bedroom | yes | - | yes | ok |

## Deviations per house

- corner-football-house: 3 deviation(s): material glass colour differs across houses; material door colour differs across houses; room child-2 on upper-floor (bedroom): no window, sliding or outside door, or passage
- courtyard-pool-house: 2 deviation(s): material glass colour differs across houses; material textile colour differs across houses
- garden-veranda-house: 4 deviation(s): material glass colour differs across houses; material textile colour differs across houses; material pipe-steel colour differs across houses; room kitchen on ground-floor (kitchen): no window, sliding or outside door, or passage
- hillside-badminton-house: 3 deviation(s): material glass colour differs across houses; material fabric colour differs across houses; room child-room on ground-floor (bedroom): no window, sliding or outside door, or passage
- slope-cantilever-house: 1 deviation(s): material glass colour differs across houses
- stacked-box-house: 2 deviation(s): material glass colour differs across houses; material fabric colour differs across houses
- street-court-house: 3 deviation(s): material glass colour differs across houses; material door colour differs across houses; material pipe-steel colour differs across houses
- twin-cantilever-house: 2 deviation(s): material glass colour differs across houses; room study on upper-floor (study): no window, sliding or outside door, or passage
