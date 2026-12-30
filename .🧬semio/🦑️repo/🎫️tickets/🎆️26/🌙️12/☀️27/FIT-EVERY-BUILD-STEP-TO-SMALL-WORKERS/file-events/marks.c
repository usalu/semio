#include <CoreServices/CoreServices.h>
#include <stdio.h>
#include <sys/time.h>
#include <stdlib.h>
#include <fcntl.h>
#include <stdlib.h>
#include <unistd.h>
static double now(void){struct timeval t;gettimeofday(&t,0);return t.tv_sec+t.tv_usec/1e6;}
static void cb(ConstFSEventStreamRef s,void*i,size_t n,void*p,const FSEventStreamEventFlags f[],const FSEventStreamEventId id[]){char**paths=p;for(size_t k=0;k<n;k++){if(getenv("MARKS")&&!(f[k]&7))continue;printf("%.2f %08x %llu %s\n",now(),(unsigned)f[k],id[k],paths[k]);}fflush(stdout);}
int main(int c,char**v){CFStringRef r=CFStringCreateWithCString(0,v[1],kCFStringEncodingUTF8);CFArrayRef a=CFArrayCreate(0,(const void**)&r,1,&kCFTypeArrayCallBacks);
FSEventStreamRef s=FSEventStreamCreate(0,cb,0,a,kFSEventStreamEventIdSinceNow,0.005,kFSEventStreamCreateFlagFileEvents|kFSEventStreamCreateFlagNoDefer|kFSEventStreamCreateFlagWatchRoot);
FSEventStreamSetDispatchQueue(s,dispatch_queue_create("raw",0));FSEventStreamStart(s);sleep(1);int n=atoi(v[2]);char b[1200];for(int k=0;k<n;k++){snprintf(b,sizeof b,"%s/f%d",v[1],k);close(open(b,O_CREAT|O_WRONLY,0644));printf("%.2f wrote f%d\n",now(),k);fflush(stdout);usleep(500000);}sleep(atoi(v[3]));return 0;}
