from pathlib import Path
from copy import copy
from zipfile import ZIP_DEFLATED, ZipFile

root = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/👁️viewer/🧪️tests/🧫️fixtures")
base = ZipFile(root / "chart.xlsx")

def reference(slot, column, values):
    points = "".join(f'<pt idx="{index}"><v>{value}</v></pt>' for index, value in enumerate(values))
    return f'<{slot}><numRef><f>Data!${column}$2:${column}${len(values)+1}</f><numCache><formatCode>General</formatCode><ptCount val="{len(values)}"/>{points}</numCache></numRef></{slot}>'

for name, values, xs in [("pie", [1, 1, 2], None), ("doughnut", [1, 2, 1], None), ("area", [-3, 2, 6, -1], None), ("scatter", [9, -3, 3], [-10, 2, 100])]:
    series = '<ser><idx val="0"/><order val="0"/>'
    series += ('<marker><symbol val="circle"/></marker>' + reference('xVal', 'A', xs) + reference('yVal', 'B', values)) if xs else reference('val', 'B', values)
    series += '</ser>'
    axes = ''
    if name == 'scatter':
        plot = f'<scatterChart><scatterStyle val="marker"/>{series}<axId val="10"/><axId val="20"/></scatterChart>'
        axes = '<valAx><axId val="10"/><scaling><orientation val="minMax"/></scaling><axPos val="b"/><crossAx val="20"/></valAx><valAx><axId val="20"/><scaling><orientation val="minMax"/></scaling><axPos val="l"/><crossAx val="10"/></valAx>'
    elif name == 'area':
        plot = f'<areaChart><grouping val="standard"/>{series}<axId val="10"/><axId val="20"/></areaChart>'
        axes = '<catAx><axId val="10"/><scaling><orientation val="minMax"/></scaling><axPos val="b"/><crossAx val="20"/></catAx><valAx><axId val="20"/><scaling><orientation val="minMax"/></scaling><axPos val="l"/><crossAx val="10"/></valAx>'
    elif name == 'doughnut':
        plot = f'<doughnutChart>{series}<holeSize val="60"/></doughnutChart>'
    else:
        plot = f'<pieChart>{series}</pieChart>'
    chart = f'<chartSpace xmlns="http://schemas.openxmlformats.org/drawingml/2006/chart"><chart><plotArea>{plot}{axes}</plotArea><plotVisOnly val="1"/></chart></chartSpace>'
    rows = ''.join(f'<row r="{i+2}"><c r="A{i+2}"><v>{xs[i] if xs else i+1}</v></c><c r="B{i+2}"><v>{value}</v></c></row>' for i, value in enumerate(values))
    sheet = f'<worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><sheetData>{rows}</sheetData><drawing xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships" r:id="rId1"/></worksheet>'
    with ZipFile(root / f'{name}-chart.xlsx', 'w', compression=ZIP_DEFLATED) as output:
        for item in base.infolist():
            data = base.read(item.filename)
            if item.filename == 'xl/charts/chart1.xml': data = chart.encode()
            if item.filename == 'xl/worksheets/sheet1.xml': data = sheet.encode()
            if item.filename == 'xl/drawings/drawing1.xml': data = data.replace(b'<row>1</row>', b'<row>2</row>', 1)
            output.writestr(copy(item), data)
