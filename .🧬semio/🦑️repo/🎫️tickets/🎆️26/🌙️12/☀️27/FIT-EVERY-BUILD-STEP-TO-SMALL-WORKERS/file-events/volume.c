#include <CoreServices/CoreServices.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>
#define SLOTS 4096
static struct{char k[200];unsigned long n;}t[SLOTS];static unsigned long total,dropped,scan;static const char*home;
static void add(const char*k){unsigned h=5381;for(const char*c=k;*c;c++)h=h*33+(unsigned char)*c;for(int i=0;i<SLOTS;i++){int s=(h+i)%SLOTS;if(!t[s].n){strncpy(t[s].k,k,199);t[s].n=1;return;}if(!strcmp(t[s].k,k)){t[s].n++;return;}}}
static void cb(ConstFSEventStreamRef s,void*i,size_t n,void*p,const FSEventStreamEventFlags f[],const FSEventStreamEventId id[]){char**q=p;for(size_t k=0;k<n;k++){total++;if(f[k]&(kFSEventStreamEventFlagUserDropped|kFSEventStreamEventFlagKernelDropped))dropped++;if(f[k]&kFSEventStreamEventFlagMustScanSubDirs)scan++;char b[200];const char*a=q[k];if(!strncmp(a,"/System/Volumes/Data",20))a+=20;int parts=!strncmp(a,home,strlen(home))?(!strncmp(a+strlen(home),"/Documents/semio/",17)?6:6):4,c=0,j=0;for(;a[j]&&j<199;j++){if(a[j]=='/'&&++c>parts)break;b[j]=a[j];}b[j]=0;add(b);}}
static int cmp(const void*a,const void*b){unsigned long x=*(unsigned long*)((char*)a+200),y=*(unsigned long*)((char*)b+200);return x<y?1:x>y?-1:0;}
int main(int c,char**v){home=getenv("HOME");CFStringRef r=CFSTR("/System/Volumes/Data");CFArrayRef a=CFArrayCreate(0,(const void**)&r,1,&kCFTypeArrayCallBacks);FSEventStreamRef s=FSEventStreamCreate(0,cb,0,a,kFSEventStreamEventIdSinceNow,0.5,kFSEventStreamCreateFlagFileEvents);dispatch_queue_t q=dispatch_queue_create("volume",0);FSEventStreamSetDispatchQueue(s,q);FSEventStreamStart(s);int n=atoi(v[1]);sleep(n);FSEventStreamStop(s);FSEventStreamInvalidate(s);dispatch_sync(q,^{});qsort(t,SLOTS,sizeof t[0],cmp);printf("events %lu in %d s = %.0f a second, dropped marks %lu, must-scan marks %lu\n",total,n,(double)total/n,dropped,scan);for(int i=0;i<26&&t[i].n;i++)printf("%8.1f /s %5.1f %%  %s\n",(double)t[i].n/n,100.0*t[i].n/total,t[i].k);return 0;}
