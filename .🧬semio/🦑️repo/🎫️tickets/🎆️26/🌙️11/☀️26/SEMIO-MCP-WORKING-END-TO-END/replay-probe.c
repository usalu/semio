#include <CoreServices/CoreServices.h>
#include <sys/stat.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>
static const char *root; static size_t total, cache, userdropped, histdone; static time_t t0; static FILE*out;
static void cb(ConstFSEventStreamRef s,void*i,size_t n,void*p,const FSEventStreamEventFlags*f,const FSEventStreamEventId*ids){
 char **paths=p; for(size_t k=0;k<n;k++){ total++; if(out)fprintf(out,"%s\n",paths[k]); if(strstr(paths[k],"/.cache/"))cache++; if(f[k]&kFSEventStreamEventFlagUserDropped)userdropped++; if(f[k]&kFSEventStreamEventFlagHistoryDone)histdone++; } }
int main(int argc,char**argv){
 root=argv[1]; double back=atof(argv[2]); int secs=atoi(argv[3]); int excl=atoi(argv[4]);
 struct stat st; stat(root,&st);
 FSEventStreamEventId since = back<0 ? kFSEventStreamEventIdSinceNow : FSEventsGetLastEventIdForDeviceBeforeTime(st.st_dev,time(NULL)-(time_t)(back*3600));
 printf("since=%llu current=%llu\n",(unsigned long long)since,(unsigned long long)FSEventsGetCurrentEventId());
 CFStringRef r=CFStringCreateWithCString(NULL,root,kCFStringEncodingUTF8); CFArrayRef paths=CFArrayCreate(NULL,(const void**)&r,1,&kCFTypeArrayCallBacks);
 FSEventStreamRef s=FSEventStreamCreate(NULL,cb,NULL,paths,since,0.005,kFSEventStreamCreateFlagFileEvents|kFSEventStreamCreateFlagNoDefer|kFSEventStreamCreateFlagWatchRoot);
 if(excl){ const char*names[]={".git",".cache",".r",".ð§¬""semio/ð¦ï¸""repo/â¡ï¸""cache",".ð§¬""semio/ð¦ï¸""repo/ð«ï¸""tickets","bazel-out","bazel-bin","bazel-testlogs"}; int c=excl==1?1:8; CFStringRef es[8]; for(int k=0;k<c;k++){char b[1024]; snprintf(b,sizeof b,"%s/%s",root,names[k]); es[k]=CFStringCreateWithCString(NULL,b,kCFStringEncodingUTF8);} CFArrayRef ea=CFArrayCreate(NULL,(const void**)es,c,&kCFTypeArrayCallBacks); FSEventStreamSetExclusionPaths(s,ea);} 
 dispatch_queue_t q=dispatch_queue_create("probe",NULL); FSEventStreamSetDispatchQueue(s,q); FSEventStreamStart(s);
 out=fopen(argv[5],"w"); t0=time(NULL); for(int k=0;k<secs;k++){ sleep(1); } 
 printf("back_h=%.2f excl=%d total=%zu cache=%zu userdropped=%zu historydone=%zu\n",back,excl,total,cache,userdropped,histdone);
 fclose(out);out=NULL;FSEventStreamStop(s);FSEventStreamInvalidate(s);FSEventStreamRelease(s); return 0; }
