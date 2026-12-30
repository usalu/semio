import java.io.ByteArrayInputStream;
import java.io.InputStream;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.HashMap;
import java.util.Map;
import java.util.jar.JarInputStream;

class VerifyKotlinContract {
    public static void main(String[] args) throws Exception {
        Map<String, byte[]> files = new HashMap<>();
        for (String file : args) {
            try (var jar = new JarInputStream(Files.newInputStream(Path.of(file)))) {
                for (var entry = jar.getNextJarEntry(); entry != null; entry = jar.getNextJarEntry()) {
                    if (!entry.isDirectory()) files.putIfAbsent(entry.getName(), jar.readAllBytes());
                }
            }
        }
        var loader = new ClassLoader(ClassLoader.getPlatformClassLoader()) {
            protected Class<?> findClass(String name) throws ClassNotFoundException {
                byte[] value = files.get(name.replace('.', '/') + ".class");
                if (value == null) throw new ClassNotFoundException(name);
                return defineClass(name, value, 0, value.length);
            }

            public InputStream getResourceAsStream(String name) {
                byte[] value = files.get(name);
                return value == null ? super.getResourceAsStream(name) : new ByteArrayInputStream(value);
            }
        };
        Thread.currentThread().setContextClassLoader(loader);
        loader.loadClass("org.junit.runner.JUnitCore").getMethod("main", String[].class)
            .invoke(null, (Object) new String[] {"fleet.ContractTest"});
    }
}
