#include <CoreFoundation/CoreFoundation.h>
#include <ImageIO/ImageIO.h>
#include <stdio.h>
int inspect(const char *file, int *width, int *height) {
 CFStringRef path = CFStringCreateWithCString(NULL, file, kCFStringEncodingUTF8);
 CFURLRef url = CFURLCreateWithFileSystemPath(NULL, path, kCFURLPOSIXPathStyle, false);
 CGImageSourceRef source = CGImageSourceCreateWithURL(url, NULL);
 if (!source) return 3;
 CGImageRef image = CGImageSourceCreateImageAtIndex(source, 0, NULL);
 if (!image) return 4;
 CGDataProviderRef provider = CGImageGetDataProvider(image);
 CFDataRef pixels = provider ? CGDataProviderCopyData(provider) : NULL;
 if (!pixels || CFDataGetLength(pixels) < 4) return 5;
 CFRelease(pixels);
 *width = (int)CGImageGetWidth(image); *height = (int)CGImageGetHeight(image);
 CGImageRelease(image); CFRelease(source); CFRelease(url); CFRelease(path); return 0;
}

int rgba(const char *file, unsigned char *pixels) {
 CFStringRef path = CFStringCreateWithCString(NULL, file, kCFStringEncodingUTF8);
 CFURLRef url = CFURLCreateWithFileSystemPath(NULL, path, kCFURLPOSIXPathStyle, false);
 CGImageSourceRef source = CGImageSourceCreateWithURL(url, NULL);
 if (!source) return 3;
 CGImageRef image = CGImageSourceCreateImageAtIndex(source, 0, NULL);
 if (!image) return 4;
 CGColorSpaceRef colors = CGColorSpaceCreateDeviceRGB();
 CGContextRef context = CGBitmapContextCreate(pixels, 1, 1, 8, 4, colors, kCGImageAlphaPremultipliedLast | kCGBitmapByteOrder32Big);
 if (!context) return 5;
 CGContextDrawImage(context, CGRectMake(0,0,1,1), image);
 CGContextRelease(context); CGColorSpaceRelease(colors); CGImageRelease(image); CFRelease(source); CFRelease(url); CFRelease(path); return 0;
}

int rgba_row(const char *file, unsigned char *pixels) {
 CFStringRef path = CFStringCreateWithCString(NULL, file, kCFStringEncodingUTF8);
 CFURLRef url = CFURLCreateWithFileSystemPath(NULL, path, kCFURLPOSIXPathStyle, false);
 CGImageSourceRef source = CGImageSourceCreateWithURL(url, NULL);
 if (!source) return 3;
 CGImageRef image = CGImageSourceCreateImageAtIndex(source, 0, NULL);
 if (!image || CGImageGetWidth(image) != 4 || CGImageGetHeight(image) != 1) return 4;
 CGColorSpaceRef colors = CGColorSpaceCreateDeviceRGB();
 CGContextRef context = CGBitmapContextCreate(pixels, 4, 1, 8, 16, colors, kCGImageAlphaPremultipliedLast | kCGBitmapByteOrder32Big);
 if (!context) return 5;
 CGContextDrawImage(context, CGRectMake(0,0,4,1), image);
 CGContextRelease(context); CGColorSpaceRelease(colors); CGImageRelease(image); CFRelease(source); CFRelease(url); CFRelease(path); return 0;
}

int rgba_six(const char *file, unsigned char *pixels) {
 CFStringRef path = CFStringCreateWithCString(NULL, file, kCFStringEncodingUTF8);
 CFURLRef url = CFURLCreateWithFileSystemPath(NULL, path, kCFURLPOSIXPathStyle, false);
 CGImageSourceRef source = CGImageSourceCreateWithURL(url, NULL);
 if (!source) return 3;
 CGImageRef image = CGImageSourceCreateImageAtIndex(source, 0, NULL);
 if (!image || CGImageGetWidth(image) != 6 || CGImageGetHeight(image) != 1) return 4;
 CGColorSpaceRef colors = CGColorSpaceCreateDeviceRGB();
 CGContextRef context = CGBitmapContextCreate(pixels, 6, 1, 8, 24, colors, kCGImageAlphaPremultipliedLast | kCGBitmapByteOrder32Big);
 if (!context) return 5;
 CGContextDrawImage(context, CGRectMake(0,0,6,1), image);
 CGContextRelease(context); CGColorSpaceRelease(colors); CGImageRelease(image); CFRelease(source); CFRelease(url); CFRelease(path); return 0;
}
