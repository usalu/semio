"""🧊️ With `INTEGRATION_SOURCE` set, every Python process reads live source files from that frozen folder: a file is cloned there, with
its sha256, the first time anything reads it, and stays as it was until the integrator takes a correction. Writing a live source file
is refused. The build copy, the caches and the ticket stay the real ones."""
import builtins, hashlib, io, os, shutil

_source = os.environ.get('INTEGRATION_SOURCE')
if _source:
    _open = io.open
    _root = os.path.realpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), *[os.pardir] * 8))
    _outside = (os.path.join(_root, '.cache') + os.sep, os.path.join(_root, '.🧬semio') + os.sep)

    def _frozen(path, mode):
        if not isinstance(path, (str, bytes, os.PathLike)):
            return path
        real = os.path.realpath(os.fsdecode(os.fspath(path)))
        if not real.startswith(_root + os.sep) or real.startswith(_outside):
            return path
        relative = os.path.relpath(real, _root)
        if any(flag in mode for flag in 'wax+'):
            raise PermissionError('a copy step must not write the live tree: ' + relative)
        kept = os.path.join(_source, relative)
        if not os.path.exists(kept):
            if not os.path.isfile(real):
                return path
            os.makedirs(os.path.dirname(kept), exist_ok=True)
            shutil._semio_copy(real, kept)
            with _open(os.path.join(_source, 'sha256.txt'), 'a', encoding='utf-8') as handle:
                handle.write('%s  %s\n' % (_digest(kept), relative))
        return kept

    def _digest(path):
        with _open(path, 'rb') as handle:
            return hashlib.sha256(handle.read()).hexdigest()

    def _clone(source, target):
        with _open(source, 'rb') as read, _open(target, 'wb') as write:
            write.write(read.read())

    def _redirected(file, mode='r', *arguments, **options):
        return _open(_frozen(file, mode), mode, *arguments, **options)

    shutil._semio_copy = _clone
    builtins.open = io.open = _redirected
