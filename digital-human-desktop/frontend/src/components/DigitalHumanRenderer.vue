<template>
  <div class="dh-container" :style="containerStyle">
    <!-- 背景 -->
    <div class="dh-background" :style="backgroundStyle"></div>

    <!-- 页面元素渲染 -->
    <component
      v-for="(el, idx) in currentPage?.elements || []"
      :key="idx"
      :is="resolveComponent(el)"
      :element="el"
    ></component>
  </div>
</template>

<script setup lang="ts">
import { computed } from 'vue'

interface Position { x: number; y: number }
interface Size { width: number; height: number }

type ElementType = 'Button' | 'Text' | 'Image'

interface BaseElement {
  type: ElementType | string
  name?: string
  position?: Position
  size?: Size
  color?: string
}

interface ButtonElement extends BaseElement {
  type: 'Button'
  text?: { content?: string; textColor?: string; fontSize?: number; alignment?: string }
}

interface TextElement extends BaseElement {
  type: 'Text'
  text?: { content?: string; textColor?: string; fontSize?: number; alignment?: string }
}

interface ImageElement extends BaseElement {
  type: 'Image'
  imageURL?: string
  imageColor?: string
}

type PageElement = ButtonElement | TextElement | ImageElement | BaseElement

interface PageConfigLike {
  mainpage?: number
  screenwidth?: string
  screenheight?: string
  data?: Array<{
    name?: string
    background?: { imageURL?: string | null; imageColor?: string | null }
    elements?: PageElement[]
  }>
}

const props = defineProps<{ pageConfig: PageConfigLike }>()

const currentPage = computed(() => {
  const index = props.pageConfig?.mainpage ?? 0
  return props.pageConfig?.data?.[index]
})

const containerStyle = computed(() => ({
  position: 'relative',
  width: `${props.pageConfig?.screenwidth || '1920'}px`,
  height: `${props.pageConfig?.screenheight || '1080'}px`,
  overflow: 'hidden'
}))

const backgroundStyle = computed(() => ({
  position: 'absolute',
  inset: 0,
  background: currentPage.value?.background?.imageColor || '#F5F5F5'
}))

const DhButton = {
  props: ['element'],
  template: `
    <div class="dh-button" :style="styleObject">{{ label }}</div>
  `,
  computed: {
    label(): string {
      const el: any = this.$props.element
      return el?.text?.content || el?.name || '按钮'
    },
    styleObject(): Record<string, string> {
      const el: any = this.$props.element
      return {
        position: 'absolute',
        left: `${el?.position?.x || 0}px`,
        top: `${el?.position?.y || 0}px`,
        width: `${el?.size?.width || 100}px`,
        height: `${el?.size?.height || 50}px`,
        background: el?.color || '#8B7CF6',
        color: el?.text?.textColor || '#fff',
        fontSize: `${el?.text?.fontSize || 14}px`,
        borderRadius: '8px',
        display: 'flex',
        alignItems: 'center',
        justifyContent: 'center',
        cursor: 'pointer',
        boxShadow: '0 2px 8px rgba(0,0,0,0.1)'
      }
    }
  }
}

const DhText = {
  props: ['element'],
  template: `
    <div class="dh-text" :style="styleObject">{{ text }}</div>
  `,
  computed: {
    text(): string {
      const el: any = this.$props.element
      return el?.text?.content || el?.name || '文本'
    },
    styleObject(): Record<string, string> {
      const el: any = this.$props.element
      return {
        position: 'absolute',
        left: `${el?.position?.x || 0}px`,
        top: `${el?.position?.y || 0}px`,
        width: `${el?.size?.width || 200}px`,
        height: `${el?.size?.height || 30}px`,
        color: el?.text?.textColor || el?.color || '#333',
        fontSize: `${el?.text?.fontSize || 16}px`,
        display: 'flex',
        alignItems: 'center',
        justifyContent: 'center'
      }
    }
  }
}

const DhImage = {
  props: ['element'],
  template: `
    <div class="dh-image" :style="styleObject"><span v-if="!hasImage">🖼️</span></div>
  `,
  computed: {
    hasImage(): boolean {
      const el: any = this.$props.element
      return !!el?.imageURL
    },
    styleObject(): Record<string, string> {
      const el: any = this.$props.element
      const bg = el?.imageURL ? `url(${el.imageURL}) center/cover no-repeat` : (el?.imageColor || el?.color || '#f0f0f0')
      return {
        position: 'absolute',
        left: `${el?.position?.x || 0}px`,
        top: `${el?.position?.y || 0}px`,
        width: `${el?.size?.width || 100}px`,
        height: `${el?.size?.height || 100}px`,
        background: bg,
        borderRadius: '8px',
        display: 'flex',
        alignItems: 'center',
        justifyContent: 'center',
        fontSize: '24px'
      }
    }
  }
}

const componentMap: Record<string, any> = {
  Button: DhButton,
  Text: DhText,
  Image: DhImage
}

function resolveComponent(el: PageElement) {
  return componentMap[el?.type as string] || 'div'
}
</script>

<style scoped>
.dh-container {
  background: #0000;
}
.dh-background { }
.dh-button { user-select: none; }
.dh-text { user-select: none; }
.dh-image { user-select: none; }
</style>



