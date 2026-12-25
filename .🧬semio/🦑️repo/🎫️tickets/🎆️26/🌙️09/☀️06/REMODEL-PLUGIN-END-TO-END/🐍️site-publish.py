"""📤️ Turns the bundled static site into the folder of remodel.semio-tech.com: no development script, own title, only the assets remodel serves, CNAME and .nojekyll. Keeps .git and README.md. Usage: site-publish.py <site> <target>"""
import os, re, shutil, sys

site, target = sys.argv[1:3]
if not os.path.isdir(os.path.join(target, ".git")):
    sys.exit("the target is not the site repository")
UNUSED = ("🖼️assets/🖼️images", "🖼️assets/🌱️metabolism", "🖼️assets/🗺️tile-proxy", "🖼️assets/🏚️abbau-aufbau", "🖼️assets/🏗️builder", "🖼️assets/📦️packages", "🖼️assets/🔍️resolver",
          "🖼️assets/🌐️published-page", "🔌️plugin-modules/📸️remodel/🧾️sources.json", "🔌️plugin-modules/📸️remodel/interfaces", "🔌️plugin-modules/📸️remodel/semio_hub_remodel_component.d.ts", "🔌️plugin-modules/🪞️vendor/🔤️guestslim-typst-fonts.bin")
page = open(os.path.join(site, "index.html"), encoding="utf8").read()
page, scripts = re.subn(r'\s*<script type="module">import \{ injectIntoGlobalHook \}.*?</script>', "", page, flags=re.S)
page, titles = re.subn(r"<title>.*?</title>", '<title>semio · Remodel</title>\n    <meta name="description" content="Turn photos and videos into textured 3D meshes in your browser." />', page)
if (scripts, titles) != (1, 1) and "injectIntoGlobalHook" in page:
    sys.exit("the page still carries the development script")
for name in os.listdir(target):
    if name not in (".git", "README.md"):
        path = os.path.join(target, name)
        shutil.rmtree(path) if os.path.isdir(path) else os.remove(path)
def ignore(folder, names):
    base = os.path.relpath(folder, site)
    return [name for name in names if name == ".DS_Store" or os.path.normpath(os.path.join(base, name)) in UNUSED]
shutil.copytree(site, target, ignore=ignore, dirs_exist_ok=True)
for name in ("index.html", "404.html", "🌐️.html"):
    open(os.path.join(target, name), "w", encoding="utf8").write(page)
open(os.path.join(target, "CNAME"), "w").write("remodel.semio-tech.com\n")
open(os.path.join(target, ".nojekyll"), "w").close()
sizes = [(os.path.getsize(os.path.join(d, f)), os.path.relpath(os.path.join(d, f), target)) for d, _, fs in os.walk(target) if ".git" not in os.path.relpath(d, target).split(os.sep) for f in fs]
print(f"{len(sizes)} files, {sum(s for s, _ in sizes) / 1e6:.1f} MB, largest {max(sizes)[0] / 1e6:.1f} MB {max(sizes)[1]}")
