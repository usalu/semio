"""Generates large XLSX workbooks and times openpyxl on them; the Rust side is the ignored test `benchmark_generated_workbooks` of `performance_laws`.

Usage: .venv/bin/python -I performance-benchmark.py <out-dir> [--rows 10000] [--columns 100] [--formulas 100000]
"""

import argparse
import time
from pathlib import Path

import openpyxl
from openpyxl.utils import get_column_letter


def numbers(sheet, rows, columns, formulas):
    for row in range(1, rows + 1):
        sheet.append([row * columns + column for column in range(columns)])


def text(sheet, rows, columns, formulas):
    for row in range(1, rows + 1):
        sheet.append([f"Record {row}-{column}" for column in range(columns)])


def formula_columns(sheet, rows, columns, formulas):
    per_row = -(-formulas // rows)
    for row in range(1, rows + 1):
        values = [row * columns + column for column in range(columns - per_row)]
        calculated = [f"=A{row}+{column}" for column in range(per_row)]
        sheet.append(values + calculated)


def chain(sheet, rows, columns, formulas):
    for row in range(1, formulas + 1):
        sheet.append([row, "=A1" if row == 1 else f"=B{row - 1}+{get_column_letter(1)}{row}"])


def timed(name, operation, work):
    started = time.perf_counter()
    result = work()
    print(f"{name}\t{operation}\t{(time.perf_counter() - started) * 1e3:.3f} ms")
    return result


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("out", type=Path)
    parser.add_argument("--rows", type=int, default=10_000)
    parser.add_argument("--columns", type=int, default=100)
    parser.add_argument("--formulas", type=int, default=100_000)
    arguments = parser.parse_args()
    arguments.out.mkdir(parents=True, exist_ok=True)
    for build in (numbers, text, formula_columns, chain):
        path = arguments.out / f"{build.__name__}.xlsx"
        book = openpyxl.Workbook(write_only=True)
        build(book.create_sheet("Sheet1"), arguments.rows, arguments.columns, arguments.formulas)
        book.save(path)
        name = path.name
        loaded = timed(name, "openpyxl-open", lambda: openpyxl.load_workbook(path))
        sheet = loaded["Sheet1"]
        timed(name, "openpyxl-typing", lambda: sheet.cell(row=min(sheet.max_row, sheet.max_row // 2 + 1), column=1, value=0.5))
        timed(name, "openpyxl-save", lambda: loaded.save(arguments.out / f"{build.__name__}.openpyxl-saved"))
        (arguments.out / f"{build.__name__}.openpyxl-saved").unlink()


if __name__ == "__main__":
    main()
