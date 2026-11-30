#include <stdio.h>
#include <stdlib.h>
#include <unistd.h>
#include <mach/mach.h>
#include <sys/sysctl.h>
static long avail(void){vm_statistics64_data_t v;mach_msg_type_number_t c=HOST_VM_INFO64_COUNT;host_statistics64(mach_host_self(),HOST_VM_INFO64,(host_info64_t)&v,&c);return (long)((v.free_count+v.inactive_count+v.purgeable_count+v.speculative_count)*16384UL/1048576UL);}
static long swapu(void){struct xsw_usage x;size_t n=sizeof x;sysctlbyname("vm.swapusage",&x,&n,0,0);return x.xsu_used>>20;}static int lvl(void){int v=0;size_t n=sizeof v;sysctlbyname("kern.memorystatus_vm_pressure_level",&v,&n,0,0);return v;}
int main(void){long held=0;for(int i=0;i<90;i++){if(held<9216){char*p=malloc(256L<<20);arc4random_buf(p,256L<<20);held+=256;}long a=avail();printf("%ds held %ld MB, available %ld MB\n",i,held,a);fflush(stdout);if(a<1500||swapu()>2600||lvl()>=4){printf("level %d swap %ld\n",lvl(),swapu());puts("own emergency stop");return 3;}usleep(700000);}puts("never ended");return 0;}
