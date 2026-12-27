<script lang="ts">
  import { onMount } from 'svelte';
  import { init, use, type ECharts } from 'echarts/core';
  import { LineChart } from 'echarts/charts';
  import { TooltipComponent, GridComponent } from 'echarts/components';
  import { SVGRenderer } from 'echarts/renderers';
  import { clock, mib, type Point } from './data';
  use([LineChart, TooltipComponent, GridComponent, SVGRenderer]);
  let { rows = [] }: { rows?: Point[] } = $props();
  let element: HTMLDivElement;
  let chart = $state.raw<ECharts>();
  onMount(() => {
    chart = init(element, undefined, { renderer: 'svg' });
    const observer = new ResizeObserver(() => chart?.resize());
    observer.observe(element);
    return () => {
      observer.disconnect();
      chart?.dispose();
    };
  });
  $effect(() => {
    if (chart && rows.length) {
      const data = rows.slice(0, 20).reverse();
      chart.setOption(
        {
          animation: false,
          grid: { left: 56, right: 20, bottom: 30, top: 20 },
          tooltip: {
            trigger: 'axis',
            renderMode: 'richText',
            backgroundColor: '#1e2b3c',
            borderWidth: 0,
            textStyle: { color: '#e8eef7' },
            valueFormatter: (v: number) => mib(v * 1024),
          },
          xAxis: {
            type: 'category',
            boundaryGap: true,
            data: data.map((r) => clock(r.ms)),
            axisTick: { show: false },
            axisLine: { show: false },
            axisLabel: { color: '#97a6ba', hideOverlap: true },
          },
          yAxis: {
            type: 'value',
            scale: true,
            min: (v: any) => Math.max(0, Math.floor(v.min / 50) * 50 - 50),
            max: (v: any) => Math.ceil(v.max / 50) * 50 + 50,
            splitNumber: 3,
            axisLabel: { color: '#97a6ba' },
            splitLine: { lineStyle: { color: '#273040', type: 'dashed' } },
          },
          series: [
            {
              type: 'line',
              name: 'Tersedia',
              data: data.map((r) => r.available / 1024),
              symbol: 'circle',
              symbolSize: 7,
              itemStyle: { color: '#5be0cb' },
              lineStyle: { width: 2.5 },
              areaStyle: {
                color: {
                  type: 'linear',
                  x: 0,
                  y: 0,
                  x2: 0,
                  y2: 1,
                  colorStops: [
                    { offset: 0, color: 'rgba(56,210,193,.30)' },
                    { offset: 1, color: 'rgba(56,210,193,.01)' },
                  ],
                },
              },
            },
          ],
        },
        true,
      );
    }
  });
</script>

<div class="chart" bind:this={element} aria-label="Grafik RAM tersedia dalam MiB"></div>
