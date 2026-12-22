"""🗃️ Validate database fixture selection and aggregates with pandas."""
import pandas as pd

records = pd.DataFrame({'Fruit': ['Apple', 'Banana', 'Apple Green'], 'Price': [10, 20, 30], 'Qty': [2, 3, 4]})
selected = records[(records.Fruit.str.startswith('Apple') & (records.Qty >= 3)) | records.Fruit.str.startswith('Banana')]
assert len(selected) == 2
assert selected.Price.count() == 2
assert selected.Fruit.count() == 2
assert selected.Price.sum() == 50
assert selected.Price.mean() == 25
assert selected.Price.max() == 30
assert selected.Price.min() == 20
assert selected.Price.prod() == 600
assert records.loc[records.Qty == 4, 'Price'].item() == 30
assert len(records[records.Fruit.str.startswith('Pear')]) == 0

assert selected.Price.var(ddof=1) == 50
assert selected.Price.var(ddof=0) == 25
assert abs(selected.Price.std(ddof=1) - 50 ** 0.5) < 1e-12
assert selected.Price.std(ddof=0) == 5
large = pd.Series([1000000000001, 1000000000002, 1000000000003], dtype='float64')
assert large.var(ddof=1) == 1
assert abs(large.var(ddof=0) - 2/3) < 1e-12
assert large.std(ddof=1) == 1
assert abs(large.std(ddof=0) - (2/3)**0.5) < 1e-12
